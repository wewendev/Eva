/// Eventos internos que permiten la comunicación entre módulos de EVA.
#[derive(Debug, Clone)]
pub enum EvaEvent {
    RuntimeStarting,

    RuntimeStarted,

    ModuleStarted {
        module: String,
    },

    SystemReady,
}