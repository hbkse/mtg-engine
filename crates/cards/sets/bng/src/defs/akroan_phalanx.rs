use crate::helpers::*;
use crate::ids::AKROAN_PHALANX;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Akroan Phalanx: Vigilance
// {2}{R}: Creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKROAN_PHALANX,
        "Akroan Phalanx",
        "{3}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(vec![mana("{2}{R}")], vec![], pump_team(1, 0))
            .with_text("{2}{R}: Creatures you control get +1/+0 until end of turn."),
    )
}
