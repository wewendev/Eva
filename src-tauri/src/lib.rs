mod core;

use core::EvaRuntime;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut eva = EvaRuntime::new();

    eva.start();

    tauri::Builder::default()
        .setup(move |_app| {
            println!("[EVA] Sistema preparado.");
            println!("[EVA] Runtime activo: {}", eva.is_running());

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running EVA");
}