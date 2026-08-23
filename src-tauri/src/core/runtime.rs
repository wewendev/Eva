//! EVA Runtime
//!
//! Núcleo responsable del ciclo de vida de EVA.

pub struct EvaRuntime {
    running: bool,
}

impl EvaRuntime {
    pub fn new() -> Self {
        Self {
            running: false,
        }
    }

    pub fn start(&mut self) {
        if self.running {
            return;
        }

        self.running = true;

        println!("[EVA] Runtime iniciado.");
    }

    pub fn stop(&mut self) {
        if !self.running {
            return;
        }

        self.running = false;

        println!("[EVA] Runtime detenido.");
    }

    pub fn is_running(&self) -> bool {
        self.running
    }
}

impl Default for EvaRuntime {
    fn default() -> Self {
        Self::new()
    }
}