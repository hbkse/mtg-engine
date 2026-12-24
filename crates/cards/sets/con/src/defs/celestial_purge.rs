use crate::ids::CELESTIAL_PURGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Celestial Purge: Exile target black or red permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CELESTIAL_PURGE, "Celestial Purge", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .color(Color::Black)
                .color(Color::Red),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
