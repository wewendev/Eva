//! Sistema de voz de EVA.

mod piper;
mod wake_word;
mod whisper;

pub use piper::PiperVoice;
pub use wake_word::WakeWordDetector;
pub use whisper::{
    VoiceEvent,
    WhisperRecognizer,
    WhisperSession,
};