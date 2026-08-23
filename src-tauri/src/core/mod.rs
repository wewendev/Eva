//! Núcleo principal de EVA.

mod event_bus;
mod events;
mod runtime;

use crate::audio::AudioModule;
use crate::configuracion::EvaConfig;
use crate::inteligencia::IntelligenceModule;
use crate::sistema::SystemModule;
use crate::voz::VoiceModule;

pub use event_bus::EventBus;
pub use events::EvaEvent;
pub use runtime::EvaRuntime;

pub struct EvaCore {
    runtime: EvaRuntime,
    config: EvaConfig,
    system: SystemModule,
    audio: AudioModule,
    voice: VoiceModule,
    intelligence: IntelligenceModule,
    event_bus: EventBus,
}

impl EvaCore {
    pub fn new() -> Self {
        let event_bus = EventBus::new();

        println!("[EVA][CORE] Creando núcleo...");

        Self {
            runtime: EvaRuntime::new(),
            config: EvaConfig::load(),
            system: SystemModule::new(),
            audio: AudioModule::new(),
            voice: VoiceModule::new(),
            intelligence: IntelligenceModule::new(),
            event_bus,
        }
    }

    pub fn start(&mut self) {
        self.event_bus.publish(EvaEvent::RuntimeStarting);

        println!(
            "[EVA][CORE] {} v{}",
            self.config.name, self.config.version
        );

        self.runtime.start();

        self.event_bus.publish(EvaEvent::RuntimeStarted);

        self.system.initialize();

        self.event_bus.publish(EvaEvent::ModuleStarted {
            module: "Sistema".to_string(),
        });

        self.audio.initialize();

        self.event_bus.publish(EvaEvent::ModuleStarted {
            module: "Audio".to_string(),
        });

        self.voice.initialize();

        self.event_bus.publish(EvaEvent::ModuleStarted {
            module: "Voz".to_string(),
        });

        self.intelligence.initialize();

        self.event_bus.publish(EvaEvent::ModuleStarted {
            module: "Inteligencia".to_string(),
        });

        self.event_bus.publish(EvaEvent::SystemReady);

        println!("[EVA][CORE] Todos los módulos base están preparados.");
        println!("[EVA][CORE] EVA está lista.");
    }

    pub fn is_running(&self) -> bool {
        self.runtime.is_running()
    }

    pub fn event_bus(&self) -> EventBus {
        self.event_bus.clone()
    }
}

impl Default for EvaCore {
    fn default() -> Self {
        Self::new()
    }
}