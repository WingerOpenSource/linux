<p align="center">
  <img src="wingerdash.jpg" alt="Winger Dash" width="200" style="border-radius: 28px;">
</p>

<h1 align="center">Winger Dash Launcher — Linux</h1>

<p align="center">
  Лаунчер Winger Dash (WDPS) для <b>Linux</b>: устанавливает игру и запускает её через <b>Proton</b>.
</p>

<p align="center">
  <a href="README.md">English</a> · <b>Русский</b>
</p>

Другие системы: [Windows](https://github.com/WingerOpenSource/windows) · [Android](https://github.com/WingerOpenSource/android)

## Установка

1. Скачайте `WingerDashSetup-linux-x64.tar.gz` из [последнего релиза](https://github.com/WingerOpenSource/linux/releases/latest).
2. Распакуйте архив и запустите `WingerDashSetup`.
3. Откройте **Winger Dash** в меню приложений, нажмите **Установить** и выберите диск.

Лаунчер устанавливается в `~/.local/opt/winger-dash-launcher`. Чтобы удалить его, выберите **Удалить** в контекстном меню ярлыка или выполните `WingerDashLauncher --uninstall`. Игра, сохранения и Proton останутся.

## Proton

Winger Dash — игра для Windows, поэтому лаунчер запускает её через Proton. Обычный Wine не используется.

- Proton ищется в Steam (обычном, Flatpak и Snap), во всех библиотеках Steam и в системных папках.
- Порядок выбора: GE-Proton, затем стабильный Proton от Valve, затем остальные сборки; берётся самая новая.
- Если Proton нет, лаунчер сообщит об этом и предложит установить GE-Proton (загрузка около 600 МБ, на диске около 2,5 ГБ).
- Если установлен [`umu-run`](https://github.com/Open-Wine-Components/umu-launcher), Proton работает внутри Steam Linux Runtime (рекомендуется). Без него Proton запускается напрямую и требует `python3`.
- Переменная `PROTONPATH` задаёт папку конкретной сборки Proton.

## Настройки

| Настройка | Что делает |
|---|---|
| Язык | Русский или английский. По умолчанию — язык системы |
| `-noboarder` | Окно игры без рамок на весь экран |
| `-fixwindow` | Только передаётся игре: на Linux окном управляет оконный менеджер |
| Папка установки | Переносит игру на другой диск |
| Удалить игру | Удаляет файлы игры, сохранения остаются |

## Файлы

| Путь | Содержимое |
|---|---|
| `~/.config/WingerDash/config.json` | Настройки |
| `~/.local/share/Winger Dash` | Игра, если не выбран другой диск |
| `~/.local/share/WingerDash/prefix` | Префикс Proton с сохранениями |
| `~/.local/share/WingerDash/proton` | GE-Proton, установленный лаунчером |
| `~/.local/share/WingerDash/proton.log` | Журнал последнего запуска |

## Ошибки

| Код | Значение | Что делать |
|---|---|---|
| `IVALID_SERVER` | Не удалось скачать игру | Проверить интернет и повторить |
| `FAKE_DISC` | Не удалось записать или перенести файлы | Проверить свободное место и права |
| `DEL_ERR` | Не удалось удалить игру | Закрыть игру и повторить |
| `CONNECT_ERR` | Порт `127.0.0.1:47811` занят другой программой | Закрыть её и перезапустить лаунчер |
| `LAUNCH_ERR` | Игра не запустилась | Посмотреть `proton.log` |
| `PROTON_ERR` | Не удалось установить GE-Proton | Проверить интернет и свободное место |

## Сборка

```bash
cargo build --release -p winger-dash-launcher
cp target/release/WingerDashLauncher Installer/payload/WingerDashLauncher
cargo build --release -p wdps-installer
```

Тесты: `cargo test --workspace`. GitHub Actions собирает каждый push в `main` и каждый pull request; тег вида `v1.4` дополнительно публикует релиз.

## Лицензия

[GNU GPL v3](LICENSE). Основан на [лаунчере для Windows](https://github.com/WingerOpenSource/windows).
