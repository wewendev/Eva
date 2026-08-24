//! Núcleo principal de EVA.

mod runtime;

use crate::{
    audio::AudioModule,
    configuracion::EvaConfig,
    inteligencia::IntelligenceModule,
    sistema::SystemModule,
    voz::{
        PiperVoice,
        WakeWordDetector,
        WhisperRecognizer,
    },
};

pub use crate::voz::{VoiceEvent, WhisperSession};
pub use runtime::EvaRuntime;

use anyhow::Result;
use std::path::PathBuf;

pub struct EvaCore {
    runtime: EvaRuntime,
    config: EvaConfig,
    audio: AudioModule,
    system: SystemModule,
    intelligence: IntelligenceModule,
    wake_word: WakeWordDetector,
}

impl EvaCore {
    pub fn new(base_dir: PathBuf) -> Self {
        let config = EvaConfig::from_base_dir(base_dir);

        println!(
            "[EVA][CORE] {} v{}",
            config.name, config.version
        );

        Self {
            runtime: EvaRuntime::new(),
            config,
            audio: AudioModule::new(),
            system: SystemModule::new(),
            intelligence: IntelligenceModule::new(),
            wake_word: WakeWordDetector::new(),
        }
    }

    pub fn start(&mut self) {
        println!("[EVA][CORE] Iniciando...");

        self.runtime.start();

        self.system.initialize();
        self.audio.initialize();
        self.intelligence.initialize();

        println!("[EVA][CORE] EVA preparada.");
    }

    pub fn recognizer(&self) -> WhisperRecognizer {
        WhisperRecognizer::new(
            self.config.whisper_executable.clone(),
            self.config.whisper_model.clone(),
            self.config.whisper_threads,
            self.config.vad_threshold,
        )
    }

    pub fn wake_word(&self) -> &WakeWordDetector {
        &self.wake_word
    }

    pub fn respond(&self, input: &str) -> String {
        self.intelligence.respond(input)
    }

    pub fn speak(&self, text: &str) -> Result<()> {
        let piper = PiperVoice::new(
            self.config.piper_executable.clone(),
            self.config.piper_model.clone(),
            self.config.piper_speaker,
            self.config.piper_length_scale,
        );

        let audio_dir = std::env::temp_dir()
            .join("eva")
            .join("audio");

        let wav = piper.synthesize(text, &audio_dir)?;

        let result = self.audio.play_file(&wav);

        let _ = std::fs::remove_file(&wav);

        result
    }

    pub fn start_recognizer(&self) -> Result<WhisperSession> {
        self.recognizer().start()
    }
}