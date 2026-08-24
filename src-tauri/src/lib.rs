//! Punto de entrada principal de EVA.

mod audio;
mod configuracion;
mod core;
mod inteligencia;
mod sistema;
mod voz;

use core::{EvaCore, VoiceEvent, WhisperSession};

use std::{
    path::PathBuf,
    sync::Arc,
    thread,
    time::Duration,
};

use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let base_dir = resolve_base_dir(app);

            println!(
                "[EVA][SYSTEM] Directorio base: {}",
                base_dir.display()
            );

            let mut eva = EvaCore::new(base_dir);

            eva.start();

            create_tray(app)?;

            let eva = Arc::new(eva);
            let voice_eva = Arc::clone(&eva);

            thread::spawn(move || {
                run_voice_loop(voice_eva);
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running EVA");
}

#[cfg(debug_assertions)]
fn resolve_base_dir(_app: &tauri::App) -> PathBuf {
    let exe = std::env::current_exe()
        .expect("No se pudo obtener la ruta del ejecutable de EVA");

    // C:\Eva\src-tauri\target\debug\eva.exe
    // Subimos hasta C:\Eva.
    exe.parent()
        .and_then(|path| path.parent())
        .and_then(|path| path.parent())
        .and_then(|path| path.parent())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::current_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
        })
}

#[cfg(not(debug_assertions))]
fn resolve_base_dir(app: &tauri::App) -> PathBuf {
    app.path()
        .resource_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
}

fn create_tray(app: &mut tauri::App) -> tauri::Result<()> {
    let quit =
        MenuItem::with_id(app, "quit", "Salir de EVA", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&quit])?;

    TrayIconBuilder::new()
        .icon(
            app.default_window_icon()
                .expect("EVA necesita un icono")
                .clone(),
        )
        .menu(&menu)
        .tooltip("EVA")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            if event.id.as_ref() == "quit" {
                app.exit(0);
            }
        })
        .build(app)?;

    println!("[EVA][SYSTEM] EVA está en segundo plano.");

    Ok(())
}

fn run_voice_loop(eva: Arc<EvaCore>) {
    let mut session = match eva.start_recognizer() {
        Ok(session) => Some(session),

        Err(error) => {
            eprintln!(
                "[EVA][VOICE] No se pudo iniciar Whisper: {error}"
            );
            return;
        }
    };

    let mut awake = false;

    println!(
        "[EVA][VOICE] Esperando palabra de activación..."
    );

    loop {
        let event = match session.as_ref() {
            Some(active_session) => active_session.recv(),

            None => {
                thread::sleep(Duration::from_millis(200));

                session = match eva.start_recognizer() {
                    Ok(new_session) => Some(new_session),

                    Err(error) => {
                        eprintln!(
                            "[EVA][VOICE] Reinicio fallido: {error}"
                        );
                        continue;
                    }
                };

                continue;
            }
        };

        let event = match event {
            Ok(event) => event,

            Err(_) => {
                if let Some(old_session) = session.take() {
                    old_session.stop();
                }

                continue;
            }
        };

        match event {
            VoiceEvent::Transcript(text) => {
                let text = text.trim();

                if text.is_empty() {
                    continue;
                }

                println!("[EVA][VOICE] {text}");

                if !awake {
                    let Some(command) =
                        eva.wake_word().detect(text)
                    else {
                        continue;
                    };

                    println!("[EVA][VOICE] EVA despertada.");

                    awake = true;

                    if command.is_empty() {
                        if let Err(error) =
                            eva.speak("Sí, Señor. Te escucho.")
                        {
                            eprintln!(
                                "[EVA][AUDIO] {error}"
                            );
                        }

                        restart_session(
                            &eva,
                            &mut session,
                        );
                    } else {
                        speak_response(
                            &eva,
                            &command,
                            &mut session,
                        );

                        awake = false;
                    }
                } else {
                    speak_response(
                        &eva,
                        text,
                        &mut session,
                    );

                    awake = false;
                }
            }

            VoiceEvent::ProcessStopped => {
                eprintln!("[EVA][VOICE] Whisper se detuvo.");

                if let Some(old_session) = session.take() {
                    old_session.stop();
                }
            }

            VoiceEvent::Error(error) => {
                eprintln!("[EVA][VOICE] {error}");
            }
        }
    }
}

fn speak_response(
    eva: &EvaCore,
    command: &str,
    session: &mut Option<WhisperSession>,
) {
    let response = eva.respond(command);

    if response.trim().is_empty() {
        restart_session(eva, session);
        return;
    }

    println!("[EVA] {response}");

    if let Err(error) = eva.speak(&response) {
        eprintln!("[EVA][AUDIO] {error}");
    }

    restart_session(eva, session);
}

fn restart_session(
    eva: &EvaCore,
    session: &mut Option<WhisperSession>,
) {
    if let Some(old_session) = session.take() {
        old_session.stop();
    }

    thread::sleep(Duration::from_millis(150));

    match eva.start_recognizer() {
        Ok(new_session) => {
            *session = Some(new_session);

            println!(
                "[EVA][VOICE] Volviendo a espera..."
            );
        }

        Err(error) => {
            eprintln!(
                "[EVA][VOICE] No se pudo reiniciar Whisper: {error}"
            );
        }
    }
}