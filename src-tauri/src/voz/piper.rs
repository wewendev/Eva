//! Motor TTS local de EVA basado en Piper.

use anyhow::{bail, Context, Result};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone)]
pub struct PiperVoice {
    executable: PathBuf,
    model: PathBuf,
    speaker: u32,
    length_scale: f32,
}

impl PiperVoice {
    pub fn new(
        executable: PathBuf,
        model: PathBuf,
        speaker: u32,
        length_scale: f32,
    ) -> Self {
        Self {
            executable,
            model,
            speaker,
            length_scale,
        }
    }

    pub fn validate(&self) -> Result<()> {
        if !self.executable.exists() {
            bail!(
                "No se encontró Piper en: {}",
                self.executable.display()
            );
        }

        if !self.model.exists() {
            bail!(
                "No se encontró el modelo de voz en: {}",
                self.model.display()
            );
        }

        Ok(())
    }

    pub fn synthesize(
        &self,
        text: &str,
        output_dir: &Path,
    ) -> Result<PathBuf> {
        self.validate()?;

        if text.trim().is_empty() {
            bail!("No se puede generar voz para texto vacío");
        }

        fs::create_dir_all(output_dir)
            .with_context(|| {
                format!(
                    "No se pudo crear {}",
                    output_dir.display()
                )
            })?;

        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .context("Reloj del sistema inválido")?
            .as_millis();

        let output_file =
            output_dir.join(format!("eva_{timestamp}.wav"));

        let mut command = Command::new(&self.executable);

        command
            .arg("--model")
            .arg(&self.model)
            .arg("--speaker")
            .arg(self.speaker.to_string())
            .arg("--length_scale")
            .arg(self.length_scale.to_string())
            .arg("--output_file")
            .arg(&output_file)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());

        hide_console(&mut command);

        let mut child: Child = command
            .spawn()
            .context("No se pudo iniciar Piper")?;

        {
            let stdin = child
                .stdin
                .as_mut()
                .context("No se pudo acceder al stdin de Piper")?;

            stdin
                .write_all(text.as_bytes())
                .context("No se pudo enviar texto a Piper")?;
        }

        let output = child
            .wait_with_output()
            .context("Error esperando a Piper")?;

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);

            bail!(
                "Piper terminó con error: {}",
                error.trim()
            );
        }

        if !output_file.exists() {
            bail!(
                "Piper no generó {}",
                output_file.display()
            );
        }

        Ok(output_file)
    }
}

#[cfg(target_os = "windows")]
fn hide_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;

    command.creation_flags(0x08000000);
}

#[cfg(not(target_os = "windows"))]
fn hide_console(_command: &mut Command) {}