#![windows_subsystem = "windows"]

use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
};
use std::path::PathBuf;
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use wry::{WebContext, WebViewBuilder};

const TARGET_URL: &str = "https://yandex.ru";

// Кастомные CSS-стили (тёмные скроллбары и компактность)
const CUSTOM_STYLE_SCRIPT: &str = r#"
(function() {
    const style = document.createElement('style');
    style.textContent = `
        ::-webkit-scrollbar { width: 6px; height: 6px; }
        ::-webkit-scrollbar-track { background: #121212; }
        ::-webkit-scrollbar-thumb { background: #333; border-radius: 3px; }
        ::-webkit-scrollbar-thumb:hover { background: #ffcc00; }
    `;
    document.head.appendChild(style);
})();
"#;

fn get_data_dir() -> PathBuf {
    let mut path = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    path.pop();
    path.push("profile_data");
    let _ = std::fs::create_dir_all(&path);
    path
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoop::new();

    let window = WindowBuilder::new()
        .with_title("Yamux")
        .with_inner_size(LogicalSize::new(1160.0, 740.0))
        .with_min_inner_size(LogicalSize::new(360.0, 140.0))
        .build(&event_loop)
        .unwrap();

    let mut web_context = WebContext::new(Some(get_data_dir()));

    let _webview = WebViewBuilder::new(&window)
        .with_web_context(&mut web_context)
        .with_url(TARGET_URL)
        .with_initialization_script(CUSTOM_STYLE_SCRIPT)
        .with_devtools(false)
        .build()?;

    // Горячая клавиша Alt + M для переключения игрового оверлея
    let hotkey_manager = GlobalHotKeyManager::new().unwrap();
    let overlay_hotkey = HotKey::new(Some(Modifiers::ALT), Code::KeyM);
    let _ = hotkey_manager.register(overlay_hotkey);

    let hotkey_receiver = GlobalHotKeyEvent::receiver();
    let mut is_overlay_mode = false;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Poll;

        if let Ok(hk_event) = hotkey_receiver.try_recv() {
            if hk_event.id == overlay_hotkey.id() && hk_event.state == HotKeyState::Pressed {
                is_overlay_mode = !is_overlay_mode;

                if is_overlay_mode {
                    window.set_always_on_top(true);
                    window.set_decorations(false);
                    window.set_inner_size(LogicalSize::new(420.0, 160.0));
                } else {
                    window.set_always_on_top(false);
                    window.set_decorations(true);
                    window.set_inner_size(LogicalSize::new(1160.0, 740.0));
                }
            }
        }

        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}
