//! Ciclo de vida principal de EVA.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeState {
    Created,
    Starting,
    Running,
}

pub struct EvaRuntime {
    state: RuntimeState,
}

impl EvaRuntime {
    pub fn new() -> Self {
        Self {
            state: RuntimeState::Created,
        }
    }

    pub fn start(&mut self) {
        if self.state == RuntimeState::Running {
            return;
        }

        self.state = RuntimeState::Starting;
        println!("[EVA][CORE] Iniciando runtime...");

        self.state = RuntimeState::Running;
        println!("[EVA][CORE] Runtime activo.");
    }

    pub fn is_running(&self) -> bool {
        self.state == RuntimeState::Running
    }
}

impl Default for EvaRuntime {
    fn default() -> Self {
        Self::new()
    }
}