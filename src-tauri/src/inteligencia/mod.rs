//! Inteligencia inicial de EVA.
//!
//! El motor LLM llegará después.
//! Primero tenemos un enrutador local para comandos básicos.

use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Default)]
pub struct IntelligenceModule;

impl IntelligenceModule {
    pub fn new() -> Self {
        Self
    }

    pub fn initialize(&mut self) {
        println!("[EVA][INTELIGENCIA] Motor local preparado.");
    }

    pub fn respond(&self, input: &str) -> String {
        let text = normalize(input);

        if text.is_empty() {
            return String::new();
        }

        if text.contains("hola")
            || text.contains("buenos dias")
            || text.contains("buenas tardes")
            || text.contains("buenas noches")
        {
            return "Hola, Señor. Estoy aquí.".to_string();
        }

        if text.contains("quien eres") {
            return "Soy EVA, su asistente personal.".to_string();
        }

        if text.contains("como estas") {
            return "Estoy funcionando correctamente, Señor.".to_string();
        }

        if text.contains("hora") {
            return current_time_response();
        }

        if text.contains("estado") {
            return "Todos mis sistemas principales están funcionando.".to_string();
        }

        format!("He entendido: {input}")
    }
}

fn normalize(input: &str) -> String {
    input
        .to_lowercase()
        .replace('á', "a")
        .replace('é', "e")
        .replace('í', "i")
        .replace('ó', "o")
        .replace('ú', "u")
        .replace('ü', "u")
}

fn current_time_response() -> String {
    // Respuesta simple mientras no añadimos todavía
    // una dependencia de zona horaria.
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(seconds) => format!(
            "Puedo consultar la hora del sistema en una versión posterior. \
             El reloj interno está activo, con {} segundos desde el inicio de Unix.",
            seconds.as_secs()
        ),
        Err(_) => "No pude consultar el reloj del sistema.".to_string(),
    }
}