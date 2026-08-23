//! Integración de EVA con el sistema operativo.

#[derive(Debug, Default)]
pub struct SystemModule {
    initialized: bool,
}

impl SystemModule {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn initialize(&mut self) {
        if self.initialized {
            return;
        }

        self.initialized = true;
        println!("[EVA][SISTEMA] Módulo iniciado.");
    }
}