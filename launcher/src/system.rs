//! Linux helpers: processes, disk space and the game window.

use std::path::Path;

pub fn find_pids_by_name(exe_name: &str) -> Vec<u32> {
    // Proton needs a while before the game process appears, so its wrapper counts too.
    let mut pids: Vec<u32> = LAUNCHED.lock().unwrap().iter().copied().collect();
    for pid in all_pids() {
        let Ok(cmdline) = std::fs::read(format!("/proc/{pid}/cmdline")) else {
            continue;
        };
        if is_wine_process(&cmdline, exe_name) && !pids.contains(&pid) {
            pids.push(pid);
        }
    }
    pids
}

/// PID of the Proton wrapper started by this launcher, while it is alive.
static LAUNCHED: std::sync::Mutex<Option<u32>> = std::sync::Mutex::new(None);

pub fn set_launched(pid: Option<u32>) {
    *LAUNCHED.lock().unwrap() = pid;
}

fn all_pids() -> Vec<u32> {
    std::fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.parse().ok())
        .collect()
}

/// Wine processes carry the Windows path of their executable in argv[0].
fn is_wine_process(cmdline: &[u8], exe_name: &str) -> bool {
    let argv0 = cmdline.split(|&b| b == 0).next().unwrap_or_default();
    String::from_utf8_lossy(argv0)
        .rsplit(['/', '\\'])
        .next()
        .is_some_and(|name| name.eq_ignore_ascii_case(exe_name))
}

/// Parent PID from /proc/PID/stat; the process name in parentheses may contain anything.
fn parent_pid(stat: &str) -> Option<u32> {
    stat.rsplit_once(')')?.1.split_whitespace().nth(1)?.parse().ok()
}

/// Forcefully kills a process tree (taskkill /F /T /PID, or SIGKILL on Linux).
pub fn kill_pid_tree(pid: u32) {
    let parents: Vec<(u32, u32)> = all_pids()
        .into_iter()
        .filter_map(|p| {
            let stat = std::fs::read_to_string(format!("/proc/{p}/stat")).ok()?;
            Some((p, parent_pid(&stat)?))
        })
        .collect();
    let mut tree = vec![pid];
    let mut i = 0;
    while i < tree.len() {
        let parent = tree[i];
        tree.extend(parents.iter().filter(|(_, pp)| *pp == parent).map(|(p, _)| *p));
        i += 1;
    }
    for p in tree {
        unsafe {
            libc::kill(p as libc::pid_t, libc::SIGKILL);
        }
    }
}

/// Kills every running instance of the game (by image name, case-insensitive).
pub fn kill_all_game_processes() {
    for pid in find_pids_by_name(crate::consts::GAME_EXE_NAME) {
        kill_pid_tree(pid);
    }
}

/// Returns (available bytes to the caller, total bytes) for the volume containing `path`.
pub fn disk_space(path: &Path) -> Option<(u64, u64)> {
    use std::os::unix::ffi::OsStrExt;

    let mut probe = path.to_path_buf();
    while !probe.exists() {
        if !probe.pop() {
            return None;
        }
    }
    let c_path = std::ffi::CString::new(probe.as_os_str().as_bytes()).ok()?;
    unsafe {
        let mut st: libc::statvfs = std::mem::zeroed();
        if libc::statvfs(c_path.as_ptr(), &mut st) != 0 {
            return None;
        }
        let block = st.f_frsize as u64;
        Some((st.f_bavail as u64 * block, st.f_blocks as u64 * block))
    }
}

/// Applies the launch flags to the game window while the game process is alive.
/// Runs on a background thread. `pids` are game PIDs observed at launch.
pub fn run_window_watchdog(
    pids: Vec<u32>,
    noboarder: bool,
    fixwindow: bool,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
) {
    // The window jumping after Alt+Tab is a Windows problem: on Linux the window
    // manager restores it, so the flag is only passed to the game.
    let _ = (pids, fixwindow);
    if noboarder {
        if let Err(e) = make_game_fullscreen(&stop) {
            eprintln!("-noboarder: {e}");
        }
    }
}

/// Waits for the game's X11 (XWayland) window and asks the window manager to make it
/// fullscreen, which also removes the frame.
fn make_game_fullscreen(
    stop: &std::sync::atomic::AtomicBool,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::time::{Duration, Instant};
    use x11rb::connection::Connection as _;
    use x11rb::protocol::xproto::{AtomEnum, ClientMessageEvent, ConnectionExt, EventMask};

    let (conn, screen) = x11rb::connect(None)?;
    let root = conn.setup().roots[screen].root;
    let atom = |name: &str| -> Result<u32, Box<dyn std::error::Error>> {
        Ok(conn.intern_atom(false, name.as_bytes())?.reply()?.atom)
    };
    let client_list = atom("_NET_CLIENT_LIST")?;
    let wm_pid = atom("_NET_WM_PID")?;
    let wm_state = atom("_NET_WM_STATE")?;
    let fullscreen = atom("_NET_WM_STATE_FULLSCREEN")?;
    const STATE_ADD: u32 = 1;

    // The very first start also creates the Proton prefix.
    let deadline = Instant::now() + Duration::from_secs(180);
    while Instant::now() < deadline && !stop.load(std::sync::atomic::Ordering::Relaxed) {
        let pids = find_pids_by_name(crate::consts::GAME_EXE_NAME);
        let list = conn
            .get_property(false, root, client_list, AtomEnum::WINDOW, 0, u32::MAX)?
            .reply()?;
        for window in list.value32().into_iter().flatten() {
            // Windows may disappear between the two requests.
            let Ok(prop) = conn
                .get_property(false, window, wm_pid, AtomEnum::CARDINAL, 0, 1)?
                .reply()
            else {
                continue;
            };
            let pid = prop.value32().and_then(|mut v| v.next());
            if pid.is_some_and(|p| pids.contains(&p)) {
                let event =
                    ClientMessageEvent::new(32, window, wm_state, [STATE_ADD, fullscreen, 0, 1, 0]);
                conn.send_event(
                    false,
                    root,
                    EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                    event,
                )?
                // Wait for the server: closing the connection right away may drop the event.
                .check()?;
                return Ok(());
            }
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_the_game_but_not_programs_that_mention_it() {
        let exe = "Winger Dash.exe";
        assert!(is_wine_process(b"Z:\\home\\me\\Winger Dash\\Winger Dash.exe\0-noboarder\0", exe));
        assert!(!is_wine_process(b"python3\0/x/proton\0/home/me/Winger Dash.exe\0", exe));
        assert!(!is_wine_process(b"", exe));
    }

    #[test]
    fn parses_parent_pid() {
        assert_eq!(parent_pid("42 (Winger) Dash.exe) S 7 42 42 0"), Some(7));
    }

    #[test]
    fn kills_children_too() {
        let mut child = std::process::Command::new("sh")
            .args(["-c", "sleep 61.5 & wait"])
            .spawn()
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(300));
        let id = child.id();
        let kids: Vec<u32> = all_pids()
            .into_iter()
            .filter(|p| {
                std::fs::read_to_string(format!("/proc/{p}/stat"))
                    .ok()
                    .and_then(|s| parent_pid(&s))
                    == Some(id)
            })
            .collect();
        assert_eq!(kids.len(), 1);
        kill_pid_tree(id);
        child.wait().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(300));
        let cmdline = std::fs::read(format!("/proc/{}/cmdline", kids[0])).unwrap_or_default();
        assert!(cmdline.is_empty());
    }
}

// Alias to keep the extern "system" signature readable: BOOL is i32.
