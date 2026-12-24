use crate::helpers::*;
use crate::ids::AMBUSH_PARATROOPER;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flash, Flying},
};
use mtg_engine_core::card::CardDefinition;

// Ambush Paratrooper: Flash
// Flying
// {5}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMBUSH_PARATROOPER,
        "Ambush Paratrooper",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::activated(vec![mana("{5}")], vec![], pump_team(1, 1))
            .with_text("{5}: Creatures you control get +1/+1 until end of turn."),
    )
}
