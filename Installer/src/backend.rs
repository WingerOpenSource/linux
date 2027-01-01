//! Installer backend: tasks, shortcuts, registry entries and uninstall support.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use crate::payload;
use wdps_ui::{tr, trf};

pub const APP_NAME: &str = "Winger Dash Launcher";
pub const EXE_NAME: &str = "WingerDashLauncher";

#[derive(Clone, Debug)]
pub struct Task {
    pub title: String,
    pub detail: String,
    pub fraction: f32,
    pub cancel: Arc<AtomicBool>,
}

#[derive(Clone, Debug)]
pub struct Shared {
    pub dir: PathBuf,
    pub desktop_shortcut: bool,
    pub launch_after: bool,
    pub task: Option<Task>,
    pub error: Option<String>,
    pub done: bool,
    pub installing: bool,
    pub uninstalling: bool,
}

impl Shared {
    pub fn new() -> Self {
        Self {
            dir: default_install_dir(),
            desktop_shortcut: true,
            launch_after: true,
            task: None,
            error: None,
            done: false,
            installing: false,
            uninstalling: false,
        }
    }
}

/// ~/.local/opt/winger-dash-launcher
pub fn default_install_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join(".local/opt")
        .join(wdps_ui::APP_ID)
}

pub fn exe_path(dir: &Path) -> PathBuf {
    dir.join(EXE_NAME)
}

pub fn update_task(shared: &Arc<Mutex<Shared>>, ctx: &egui::Context, f: impl FnOnce(&mut Task)) {
    {
        let mut s = shared.lock().unwrap();
        if let Some(t) = s.task.as_mut() {
            f(t);
        }
    }
    ctx.request_repaint();
}

pub fn start_install(shared: Arc<Mutex<Shared>>, ctx: egui::Context) {
    {
        let mut s = shared.lock().unwrap();
        if s.task.is_some() || s.done {
            return;
        }
        s.error = None;
        if !payload::is_valid_payload(payload::LAUNCHER_EXE) {
            s.error = Some(
                tr!(
                    "В установщик не встроен лаунчер. Скачайте WingerDashSetup из релиза на GitHub.",
                    "The launcher is not embedded in this installer. Download WingerDashSetup from the GitHub release."
                )
                    .to_owned(),
            );
            s.installing = false;
            ctx.request_repaint();
            return;
        }
        s.task = Some(Task {
            title: tr!("Подготовка…", "Preparing…").into(),
            detail: String::new(),
            fraction: 0.0,
            cancel: Arc::new(AtomicBool::new(false)),
        });
    }
    ctx.request_repaint();

    let shared2 = shared.clone();
    std::thread::spawn(move || {
        let dir = { shared2.lock().unwrap().dir.clone() };
        let desktop = { shared2.lock().unwrap().desktop_shortcut };

        let result: Result<(), String> = (|| {
            let steps = 5.0;
            update_task(&shared2, &ctx, |t| {
                t.title = tr!("Создание папки…", "Creating the folder…").into();
                t.detail = dir.display().to_string();
                t.fraction = 0.05;
            });
            std::thread::sleep(std::time::Duration::from_millis(240));
            fs::create_dir_all(&dir).map_err(|e| {
                trf!("Не удалось создать папку {}: {e}", "Could not create the folder {}: {e}", dir.display())
            })?;

            update_task(&shared2, &ctx, |t| {
                t.title = tr!("Копирование файлов лаунчера…", "Copying launcher files…").into();
                t.detail = exe_path(&dir).display().to_string();
                t.fraction = 1.0 / steps;
            });
            std::thread::sleep(std::time::Duration::from_millis(260));
            payload::write_payload(&exe_path(&dir)).map_err(|e| {
                trf!("Не удалось записать файл: {e}", "Could not write the file: {e}")
            })?;

            update_task(&shared2, &ctx, |t| {
                t.title = tr!("Создание ярлыков…", "Creating shortcuts…").into();
                t.detail = tr!("Меню приложений", "Application menu").into();
                t.fraction = 2.0 / steps;
            });
            std::thread::sleep(std::time::Duration::from_millis(260));
            create_desktop_entries(&exe_path(&dir), desktop)
                .map_err(|e| trf!("Не удалось создать ярлык: {e}", "Could not create the shortcut: {e}"))?;

            update_task(&shared2, &ctx, |t| {
                t.title = tr!("Завершение установки…", "Finishing the installation…").into();
                t.detail = tr!("Готово", "Done").into();
                t.fraction = 1.0;
            });
            std::thread::sleep(std::time::Duration::from_millis(320));
            Ok(())
        })();

        let mut s = shared2.lock().unwrap();
        s.task = None;
        match result {
            Ok(()) => {
                s.done = true;
                s.installing = false;
                s.error = None;
            }
            Err(e) => {
                s.installing = false;
                s.error = Some(e);
            }
        }
        drop(s);
        ctx.request_repaint();
    });
}

/// Adds the launcher to the application menu and, optionally, to the desktop.
fn create_desktop_entries(exe: &Path, on_desktop: bool) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    use wdps_ui::desktop;

    let write = |path: &Path, data: &[u8]| {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, data)
    };
    write(&desktop::icon(), wdps_ui::LOGO_PNG)?;
    let entry = desktop::entry_contents(exe);
    write(&desktop::menu_entry(), entry.as_bytes())?;
    if let Some(path) = desktop::desktop_entry().filter(|_| on_desktop) {
        write(&path, entry.as_bytes())?;
        // Desktops only start entries that are marked as executable.
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

/// Removes the menu entry, icon and launcher. The folder is only removed when empty, so
/// nothing else the user keeps there is lost.
pub fn finish_uninstall(dir: &Path) {
    for file in wdps_ui::desktop::installed_files() {
        let _ = fs::remove_file(file);
    }
    let _ = fs::remove_file(exe_path(dir));
    let _ = fs::remove_dir(dir);
}

