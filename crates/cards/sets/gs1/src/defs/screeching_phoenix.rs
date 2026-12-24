use crate::helpers::*;
use crate::ids::SCREECHING_PHOENIX;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Screeching Phoenix: Flying
// {2}{R}: Creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCREECHING_PHOENIX,
        "Screeching Phoenix",
        "{4}{R}{R}",
        &["Phoenix"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{2}{R}")], vec![], pump_team(1, 0))
            .with_text("{2}{R}: Creatures you control get +1/+0 until end of turn."),
    )
}
