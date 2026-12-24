use crate::helpers::*;
use crate::ids::OLORO_AGELESS_ASCETIC;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef, ResolutionCost};

// Oloro, Ageless Ascetic: At the beginning of your upkeep, you gain 2 life.
// Whenever you gain life, you may pay {1}. If you do, draw a card and each opponent loses 1 life.
// At the beginning of your upkeep, if Oloro is in the command zone, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OLORO_AGELESS_ASCETIC,
        "Oloro, Ageless Ascetic",
        "{3}{W}{U}{B}",
        &["Giant", "Soldier"],
        4,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(Trigger::your_upkeep(), vec![], Effect::gain_life(2)).with_text("At the beginning of your upkeep, you gain 2 life."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 119.9: once for each life-gaining event.
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::draw(1),
                    lose(1, PlayerRef::EachOpponent),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever you gain life, you may pay {1}. If you do, draw a card and each opponent loses 1 life."),
    )
    .with_ability(
        Ability::triggered_in_command_zone(Trigger::your_upkeep(), vec![], Effect::gain_life(2))
        .with_text("At the beginning of your upkeep, if Oloro is in the command zone, you gain 2 life."),
    )
}
