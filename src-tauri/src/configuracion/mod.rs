//! Configuración central de EVA.

use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct EvaConfig {
    pub name: String,
    pub version: String,

    // Piper
    pub piper_executable: PathBuf,
    pub piper_model: PathBuf,
    pub piper_speaker: u32,
    pub piper_length_scale: f32,

    // Whisper
    pub whisper_executable: PathBuf,
    pub whisper_model: PathBuf,

    // Reconocimiento
    pub whisper_threads: u32,
    pub vad_threshold: f32,
}

impl EvaConfig {
    pub fn from_base_dir(base_dir: PathBuf) -> Self {
        Self {
            name: "EVA".to_string(),
            version: "0.1.0".to_string(),

            // Tu Piper real:
            // C:\Eva\models\piper\runtime\piper\piper.exe
            piper_executable: base_dir
                .join("models")
                .join("piper")
                .join("runtime")
                .join("piper")
                .join("piper.exe"),

            piper_model: base_dir
                .join("models")
                .join("piper")
                .join("es_ES-sharvard-medium.onnx"),

            // 1 = voz femenina que ya probaste.
            piper_speaker: 1,

            // Un poco más rápida que la velocidad normal.
            piper_length_scale: 0.90,

            // Tu Whisper real:
            // C:\Eva\runtime\whisper\bin\Release\whisper-stream.exe
            whisper_executable: base_dir
                .join("runtime")
                .join("whisper")
                .join("bin")
                .join("Release")
                .join("whisper-stream.exe"),

            whisper_model: base_dir
                .join("models")
                .join("whisper")
                .join("ggml-tiny.bin"),

            whisper_threads: 4,

            // VAD que ya probaste y funcionó.
            vad_threshold: 0.60,
        }
    }
}