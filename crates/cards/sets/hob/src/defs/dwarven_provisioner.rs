use crate::helpers::*;
use crate::ids::DWARVEN_PROVISIONER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Dwarven Provisioner: {3}{W}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWARVEN_PROVISIONER,
        "Dwarven Provisioner",
        "{1}{W}",
        &["Dwarf", "Citizen"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{3}{W}")], vec![], pump_team(1, 1))
            .with_text("{3}{W}: Creatures you control get +1/+1 until end of turn."),
    )
}
