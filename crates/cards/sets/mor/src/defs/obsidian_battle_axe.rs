use crate::helpers::*;
use crate::ids::OBSIDIAN_BATTLE_AXE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Obsidian Battle-Axe: Equipped creature gets +2/+1 and has haste.
// Whenever a Warrior creature enters, you may attach this Equipment to it.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(OBSIDIAN_BATTLE_AXE, "Obsidian Battle-Axe", "{3}", "{3}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Warrior", "Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
        .with_ability(attach_on_enters("Warrior"))
}
