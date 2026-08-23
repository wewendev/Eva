mod audio;
mod configuracion;
mod core;
mod inteligencia;
mod sistema;
mod voz;

use core::EvaCore;
use std::thread;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut eva = EvaCore::new();

    let event_bus = eva.event_bus();
    let event_receiver = event_bus.subscribe();

    thread::spawn(move || {
        while let Ok(event) = event_receiver.recv() {
            match event {
                core::EvaEvent::RuntimeStarting => {
                    println!("[EVA][EVENT] RuntimeStarting");
                }

                core::EvaEvent::RuntimeStarted => {
                    println!("[EVA][EVENT] RuntimeStarted");
                }

                core::EvaEvent::ModuleStarted { module } => {
                    println!("[EVA][EVENT] ModuleStarted: {module}");
                }

                core::EvaEvent::SystemReady => {
                    println!("[EVA][EVENT] SystemReady");
                }
            }
        }

        println!("[EVA][EVENT] Monitor detenido.");
    });

    eva.start();

    tauri::Builder::default()
        .setup(move |_app| {
            println!(
                "[EVA] Sistema preparado. Runtime activo: {}",
                eva.is_running()
            );

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running EVA");
}