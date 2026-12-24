use crate::ids::BRANCHBLIGHT_STALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Branchblight Stalker: Toxic 2 (Players dealt combat damage by this creature also get two poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRANCHBLIGHT_STALKER,
        "Branchblight Stalker",
        "{1}{G}",
        &["Phyrexian", "Elf", "Scout"],
        3,
        1,
    )
    .with_ability(Ability::toxic(2))
}
