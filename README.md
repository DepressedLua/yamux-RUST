# yamux

Минималистичный нативный клиент Яндекс Музыки для Windows, написанный на Rust (`tao` + `wry`). Использует системный движок Microsoft Edge WebView2, благодаря чему потребляет минимум оперативной памяти и не тянет за собой отдельный браузер Chromium.

## Особенности

- **Минимальная нагрузка:** нативная обвязка на Win32 и WebView2 потребляет около 50 МБ ОЗУ в простое и не влияет на FPS в играх.
- **Игровой оверлей (HUD):** глобальная комбинация `Alt + M` переключает окно в компактный мини-плеер без рамок поверх всех окон (`Always on Top`) для управления музыкой поверх игр в режиме «Окно без рамки».
- **Сохранение сессии:** авторизация и кэш сохраняются локально в папке `./profile_data` рядом с исполняемым файлом.
- **Кастомное оформление:** при запуске автоматически применяются пользовательские CSS-стили (тёмные скроллбары и настройка внешнего вида элементов).

## Установка

Скачайте готовый файл `yamux.exe` со страницы [Releases](../../releases). Установка не требуется — программа работает портативно.

## Сборка из исходного кода

```bash
git clone https://github.com
cd yamux
cargo build --release
```

----------------------------------------------------------------------------------------------------------------------------------------------------

# yamux

Minimalist native Windows client for Yandex Music written in Rust (`tao` + `wry`). Uses the system Edge WebView2 runtime to keep memory footprint low without bundling a separate Chromium instance.

## Features

- **Low Resource Overhead:** Runs on native Win32 bindings and WebView2 (~50 MB RAM idle).
- **In-Game Overlay Mode:** Press `Alt + M` globally to toggle a compact, borderless, always-on-top mini-player over borderless/windowed games.
- **Persistent Session:** Stores cookies and local cache locally in `./profile_data` next to the executable.
- **Custom Styling:** Injects custom dark scrollbars and UI tweaks on page initialization.

## Installation

Download the pre-compiled `yamux.exe` from the [Releases](../../releases) page. No installation required.

> Note: Binaries in Releases are built directly from source via GitHub Actions (`windows-latest`) to ensure build transparency.

## Build from Source

```bash
git clone https://github.com
cd yamux
cargo build --release
