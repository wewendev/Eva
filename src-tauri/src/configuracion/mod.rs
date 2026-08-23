//! Configuración central de EVA.

#[derive(Debug, Clone)]
pub struct EvaConfig {
    pub name: String,
    pub version: String,
}

impl EvaConfig {
    pub fn load() -> Self {
        Self {
            name: "EVA".to_string(),
            version: "0.1.0".to_string(),
        }
    }
}