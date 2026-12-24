use crate::helpers::*;
use crate::ids::ZEALOTS_EN_DAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::mana::Color;

// Zealots en-Dal: At the beginning of your upkeep, if all nonland permanents you control are white, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZEALOTS_EN_DAL,
        "Zealots en-Dal",
        "{3}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::Not(Box::new(one_exists(
                nonland_permanent().you_control().not_color(Color::White),
            ))),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, if all nonland permanents you control are white, you gain 1 life."),
    )
}
