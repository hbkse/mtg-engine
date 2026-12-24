use crate::helpers::*;
use crate::ids::FEAST_OF_DREAMS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Feast of Dreams: Destroy target enchanted creature or enchantment creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FEAST_OF_DREAMS, "Feast of Dreams", "{1}{B}").spell(
        vec![TargetSpec::object(enchanted_or_enchantment_creature())],
        Effect::Destroy(Objects::Target(0)),
    )
}
