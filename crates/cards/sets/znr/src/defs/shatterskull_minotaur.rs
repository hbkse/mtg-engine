use crate::helpers::*;
use crate::ids::SHATTERSKULL_MINOTAUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Shatterskull Minotaur: This spell costs {1} less to cast for each creature in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
// Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHATTERSKULL_MINOTAUR,
        "Shatterskull Minotaur",
        "{4}{R}{R}",
        &["Minotaur", "Warrior"],
        5,
        4,
    )
    .with_ability(Ability::CostsLessBy(party_size()))
    .with_keywords(&[Keyword::Haste])
}
