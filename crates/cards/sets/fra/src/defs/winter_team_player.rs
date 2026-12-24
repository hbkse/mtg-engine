use crate::helpers::*;
use crate::ids::WINTER_TEAM_PLAYER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Winter, Team Player: Convoke. Whenever you cast a noncreature spell, creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINTER_TEAM_PLAYER,
        "Winter, Team Player",
        "{4}{R}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Convoke])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            pump_all(creatures_you_control(), Amount::Fixed(1)),
        )
        .with_text("Whenever you cast a noncreature spell, creatures you control get +1/+0 until end of turn."),
    )
}
