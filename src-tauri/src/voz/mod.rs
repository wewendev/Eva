//! Sistema de voz de EVA.
//!
//! Más adelante aquí estarán:
//! - Wake word
//! - Speech-to-Text
//! - Procesamiento de voz
//! - Integración con micrófonos

#[derive(Debug, Default)]
pub struct VoiceModule {
    initialized: bool,
}

impl VoiceModule {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn initialize(&mut self) {
        if self.initialized {
            return;
        }

        self.initialized = true;
        println!("[EVA][VOZ] Módulo iniciado.");
    }
}