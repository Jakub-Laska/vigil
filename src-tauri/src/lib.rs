use tauri::Manager;
use std::process::Command;
use winapi::um::winuser::{
    FindWindowA, FindWindowExA, SetParent,
};
use std::ptr::null_mut;
use dirs;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }

      let window = app.get_webview_window("main").unwrap();

      // NIE deklaracja — tylko wywołanie
      attach_to_desktop(&window);

      Ok(())
    })
    .invoke_handler(tauri::generate_handler![open_terminal])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}

#[tauri::command]
fn open_terminal() {
    let desktop = dirs::desktop_dir().unwrap();

    Command::new("wt")
        .arg("-d")
        .arg(desktop)
        .spawn()
        .expect("failed");
}

fn attach_to_desktop(window: &tauri::WebviewWindow) {
    unsafe {
        let progman = FindWindowA(
            b"Progman\0".as_ptr() as *const i8,
            null_mut(),
        );

        // trigger WorkerW
        FindWindowExA(
            progman,
            null_mut(),
            b"WorkerW\0".as_ptr() as *const i8,
            null_mut(),
        );

        // UWAGA: Tauri v2 - handle okna (Windows only)
        let hwnd = window.hwnd().unwrap().0 as isize;

        SetParent(hwnd as *mut _, progman as *mut _);
    }
}