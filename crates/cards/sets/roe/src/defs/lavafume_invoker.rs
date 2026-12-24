use crate::helpers::*;
use crate::ids::LAVAFUME_INVOKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Lavafume Invoker: {8}: Creatures you control get +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAVAFUME_INVOKER,
        "Lavafume Invoker",
        "{2}{R}",
        &["Goblin", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{8}")], vec![], pump_team(3, 0))
            .with_text("{8}: Creatures you control get +3/+0 until end of turn."),
    )
}
