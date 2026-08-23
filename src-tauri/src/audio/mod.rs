//! Gestión de entrada y salida de audio de EVA.

#[derive(Debug, Default)]
pub struct AudioModule {
    initialized: bool,
}

impl AudioModule {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn initialize(&mut self) {
        if self.initialized {
            return;
        }

        self.initialized = true;
        println!("[EVA][AUDIO] Módulo iniciado.");
    }
}