use crate::ids::MIRE_BLIGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mire Blight: Enchant creature
// When enchanted creature is dealt damage, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(MIRE_BLIGHT, "Mire Blight", "{B}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached()),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("When enchanted creature is dealt damage, destroy it."),
    )
}
