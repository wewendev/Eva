//! Reconocimiento de voz mediante whisper.cpp.

use anyhow::{bail, Context, Result};
use std::{
    io::{BufRead, BufReader, Read},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, Sender},
    thread,
};

#[derive(Debug, Clone)]
pub enum VoiceEvent {
    Transcript(String),
    ProcessStopped,
    Error(String),
}

pub struct WhisperSession {
    child: Child,
    receiver: Receiver<VoiceEvent>,
}

impl WhisperSession {
    pub fn recv(&self) -> Result<VoiceEvent, mpsc::RecvError> {
        self.receiver.recv()
    }

    pub fn stop(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Debug, Clone)]
pub struct WhisperRecognizer {
    executable: PathBuf,
    model: PathBuf,
    threads: u32,
    vad_threshold: f32,
}

impl WhisperRecognizer {
    pub fn new(
        executable: PathBuf,
        model: PathBuf,
        threads: u32,
        vad_threshold: f32,
    ) -> Self {
        Self {
            executable,
            model,
            threads,
            vad_threshold,
        }
    }

    pub fn validate(&self) -> Result<()> {
        if !self.executable.exists() {
            bail!(
                "No se encontró whisper-stream en: {}",
                self.executable.display()
            );
        }

        if !self.model.exists() {
            bail!(
                "No se encontró el modelo Whisper en: {}",
                self.model.display()
            );
        }

        Ok(())
    }

    pub fn start(&self) -> Result<WhisperSession> {
        self.validate()?;

        let mut command = Command::new(&self.executable);

        command
            .arg("-m")
            .arg(&self.model)
            .arg("-l")
            .arg("es")
            .arg("-t")
            .arg(self.threads.to_string())
            .arg("--step")
            .arg("0")
            .arg("--length")
            .arg("30000")
            .arg("-vth")
            .arg(self.vad_threshold.to_string())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .stdin(Stdio::null());

        hide_console(&mut command);

        let mut child = command
            .spawn()
            .context("No se pudo iniciar whisper-stream")?;

        let stdout = child
            .stdout
            .take()
            .context("No se pudo capturar stdout de Whisper")?;

        let stderr = child
            .stderr
            .take()
            .context("No se pudo capturar stderr de Whisper")?;

        let (tx, rx) = mpsc::channel();

        spawn_stdout_parser(stdout, tx.clone());
        spawn_stderr_logger(stderr);

        Ok(WhisperSession {
            child,
            receiver: rx,
        })
    }
}

fn spawn_stdout_parser<R>(reader: R, tx: Sender<VoiceEvent>)
where
    R: Read + Send + 'static,
{
    thread::spawn(move || {
        let reader = BufReader::new(reader);

        let mut inside_transcription = false;
        let mut current_text = String::new();

        for line_result in reader.lines() {
            let line = match line_result {
                Ok(line) => line,
                Err(error) => {
                    let _ = tx.send(VoiceEvent::Error(format!(
                        "Error leyendo Whisper: {error}"
                    )));
                    return;
                }
            };

            let trimmed = line.trim();

            if trimmed.starts_with("### Transcription")
                && trimmed.contains("START")
            {
                inside_transcription = true;
                current_text.clear();
                continue;
            }

            if trimmed.starts_with("### Transcription")
                && trimmed.contains("END")
            {
                inside_transcription = false;

                let text = clean_transcript(&current_text);

                if !text.is_empty() {
                    let _ = tx.send(VoiceEvent::Transcript(text));
                }

                current_text.clear();
                continue;
            }

            if !inside_transcription {
                continue;
            }

            if let Some(close_bracket) = trimmed.find(']') {
                let text = trimmed[close_bracket + 1..].trim();

                if !text.is_empty() {
                    if !current_text.is_empty() {
                        current_text.push(' ');
                    }

                    current_text.push_str(text);
                }
            } else if !trimmed.is_empty() {
                if !current_text.is_empty() {
                    current_text.push(' ');
                }

                current_text.push_str(trimmed);
            }
        }

        let _ = tx.send(VoiceEvent::ProcessStopped);
    });
}

fn spawn_stderr_logger<R>(reader: R)
where
    R: Read + Send + 'static,
{
    thread::spawn(move || {
        let reader = BufReader::new(reader);

        for line in reader.lines().flatten() {
            let line = line.trim();

            if !line.is_empty() {
                println!("[EVA][WHISPER] {line}");
            }
        }
    });
}

fn clean_transcript(input: &str) -> String {
    input
        .replace("[Música]", "")
        .replace("[MÚSICA]", "")
        .replace("(Música)", "")
        .replace("(MÚSICA)", "")
        .trim()
        .to_string()
}

#[cfg(target_os = "windows")]
fn hide_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;

    command.creation_flags(0x08000000);
}

#[cfg(not(target_os = "windows"))]
fn hide_console(_command: &mut Command) {}