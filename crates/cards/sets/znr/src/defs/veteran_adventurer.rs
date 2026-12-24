use crate::helpers::*;
use crate::ids::VETERAN_ADVENTURER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Veteran Adventurer: Veteran Adventurer is also a Cleric, Rogue, Warrior, and Wizard.
// This spell costs {1} less to cast for each creature in your party.
// Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VETERAN_ADVENTURER,
        "Veteran Adventurer",
        "{5}{G}",
        &["Human"],
        5,
        5,
    )
    .with_ability(Ability::is_also_creature_types(&[
        "Cleric", "Rogue", "Warrior", "Wizard",
    ]))
    // Rule 601.2f: the party counted as the spell is cast (the spell
    // itself is on the stack, not a creature you control).
    .with_ability(Ability::CostsLessBy(party_size()))
    .with_keywords(&[Keyword::Vigilance])
}
