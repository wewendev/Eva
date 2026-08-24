//! Detección de activación de EVA.

#[derive(Debug, Default, Clone, Copy)]
pub struct WakeWordDetector;

impl WakeWordDetector {
    pub fn new() -> Self {
        Self
    }

    pub fn detect(&self, text: &str) -> Option<String> {
        let normalized = normalize(text);

        if normalized.is_empty() {
            return None;
        }

        let wake_phrases = [
            "oye eva",
            "hey eva",
            "eva despierta",
            "eva escucha",
            "eva",
        ];

        for phrase in wake_phrases {
            if normalized == phrase {
                return Some(String::new());
            }

            if let Some(rest) = normalized.strip_prefix(&format!("{phrase} ")) {
                return Some(rest.trim().to_string());
            }
        }

        None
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
        .replace(',', " ")
        .replace('.', " ")
        .replace('¿', " ")
        .replace('?', " ")
        .replace('¡', " ")
        .replace('!', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}