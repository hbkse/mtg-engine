use crate::helpers::*;
use crate::ids::CHARISMATIC_VANGUARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Charismatic Vanguard: {4}{W}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARISMATIC_VANGUARD,
        "Charismatic Vanguard",
        "{2}{W}",
        &["Dwarf", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{4}{W}")], vec![], pump_team(1, 1))
            .with_text("{4}{W}: Creatures you control get +1/+1 until end of turn."),
    )
}
