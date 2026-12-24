use crate::ids::SQUEES_EMBRACE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Squee's Embrace: Enchant creature
// Enchanted creature gets +2/+2.
// When enchanted creature dies, return that card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SQUEES_EMBRACE,
        "Squee's Embrace",
        "{R}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    // Rule 603.10a.
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::ReturnToHand(Objects::Triggering),
        )
        .with_text("When enchanted creature dies, return that card to its owner's hand."),
    )
}
