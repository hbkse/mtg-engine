use crate::ids::SHELTERING_LIGHT;
use mtg_engine_core::ability::Keyword::Indestructible;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sheltering Light: Target creature gains indestructible until end of turn. Scry 1. (Damage and effects that say "destroy" don't destroy the creature.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHELTERING_LIGHT, "Sheltering Light", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Indestructible),
            Effect::scry(1),
        ]),
    )
}
