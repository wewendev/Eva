//! Audio de EVA.

use anyhow::{Context, Result};
use rodio::{Decoder, DeviceSinkBuilder, Player};
use std::{fs::File, path::Path};

#[derive(Debug, Default)]
pub struct AudioModule;

impl AudioModule {
    pub fn new() -> Self {
        Self
    }

    pub fn initialize(&mut self) {
        println!("[EVA][AUDIO] Audio preparado.");
    }

    pub fn play_file(&self, path: &Path) -> Result<()> {
        let output = DeviceSinkBuilder::open_default_sink()
            .context("No se pudo abrir el dispositivo de audio")?;

        let file = File::open(path)
            .with_context(|| format!("No se pudo abrir {}", path.display()))?;

        let source =
            Decoder::try_from(file).context("No se pudo decodificar el WAV")?;

        let player = Player::connect_new(output.mixer());

        player.append(source);
        player.sleep_until_end();

        Ok(())
    }
}