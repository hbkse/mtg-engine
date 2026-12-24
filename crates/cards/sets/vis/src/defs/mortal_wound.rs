use crate::ids::MORTAL_WOUND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mortal Wound: Enchant creature
// When enchanted creature is dealt damage, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MORTAL_WOUND,
        "Mortal Wound",
        "{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached()),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("When enchanted creature is dealt damage, destroy it."),
    )
}
