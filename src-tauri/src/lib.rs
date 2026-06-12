use tauri::Manager;
use std::process::Command;

use winapi::um::winuser::{
    FindWindowA, FindWindowExA, SetParent,
};
use std::ptr::null_mut;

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

      // ✔ poprawny dostęp do okna
      let window = app.get_webview_window("main").unwrap();

      // ✔ WYWOŁANIE funkcji (to było brakujące)
      attach_to_desktop(&window);

      Ok(())
    })
    .invoke_handler(tauri::generate_handler![open_terminal])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}

#[tauri::command]
fn open_terminal() {
    Command::new("cmd")
        .args(["/C", "start", "cmd"])
        .spawn()
        .expect("failed");
}

// ✔ POPRAWNY TYP
fn attach_to_desktop(window: &tauri::WebviewWindow) {
    unsafe {
        let progman = FindWindowA(
            b"Progman\0".as_ptr() as *const i8,
            null_mut(),
        );

        FindWindowExA(
            progman,
            null_mut(),
            b"WorkerW\0".as_ptr() as *const i8,
            null_mut(),
        );

        let hwnd = window.hwnd().unwrap().0;

        SetParent(hwnd as *mut _, progman as *mut _);
    }
}