use crate::helpers::*;
use crate::ids::VETERAN_BEASTRIDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Veteran Beastrider: At the beginning of your end step, untap each creature you control.
// {2}{G}{W}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VETERAN_BEASTRIDER,
        "Veteran Beastrider",
        "{1}{G}{W}",
        &["Human", "Knight"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::Untap(Objects::Matching(creatures_you_control())),
        )
        .with_text("At the beginning of your end step, untap each creature you control."),
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{G}{W}")], vec![], pump_team(1, 1))
            .with_text("{2}{G}{W}: Creatures you control get +1/+1 until end of turn."),
    )
}
