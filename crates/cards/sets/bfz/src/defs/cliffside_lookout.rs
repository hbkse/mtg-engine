use crate::helpers::*;
use crate::ids::CLIFFSIDE_LOOKOUT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Cliffside Lookout: {4}{W}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLIFFSIDE_LOOKOUT,
        "Cliffside Lookout",
        "{W}",
        &["Kor", "Scout", "Ally"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{4}{W}")], vec![], pump_team(1, 1))
            .with_text("{4}{W}: Creatures you control get +1/+1 until end of turn."),
    )
}
