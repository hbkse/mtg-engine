use crate::ids::DEATHMARK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deathmark: Destroy target green or white creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEATHMARK, "Deathmark", "{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .color(Color::Green)
                .color(Color::White),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
