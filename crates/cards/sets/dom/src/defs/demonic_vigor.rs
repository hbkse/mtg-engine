use crate::ids::DEMONIC_VIGOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Demonic Vigor: Enchant creature
// Enchanted creature gets +1/+1.
// When enchanted creature dies, return that card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DEMONIC_VIGOR,
        "Demonic Vigor",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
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
