use crate::ids::MURDERERS_AXE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Murderer's Axe: Equipped creature gets +2/+2.
// Equip—Discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MURDERERS_AXE, "Murderer's Axe", "{4}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        // Rule 702.6a: an equip cost that isn't mana.
        .with_ability(Ability::equip_with(
            vec![Cost::DiscardCard],
            "Discard a card",
            false,
        ))
}
