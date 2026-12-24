use crate::helpers::*;
use crate::ids::MORTARION_DAEMON_PRIMARCH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, Window};

// Mortarion, Daemon Primarch: Flying
// Primarch of the Death Guard — At the beginning of your end step, you may pay {X}. If you do, create X 2/2 black Astartes Warrior creature tokens with menace. X can't be greater than the amount of life you lost this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MORTARION_DAEMON_PRIMARCH,
        "Mortarion, Daemon Primarch",
        "{5}{B}",
        &["Demon", "Primarch"],
        5,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseNumber {
                    min: 0,
                    max: Some(Amount::SumEvents {
                        event: EventFilter::life_lost(Who::You),
                        window: Window::ThisTurn,
                    }),
                },
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::ManaAmount {
                        amount: Amount::ChosenNumber,
                    },
                    then: Some(Box::new(Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("40k", token_ids::ASTARTES_WARRIOR_2_2_BLACK),
                        Amount::ChosenNumber,
                    ))),
                    otherwise: None,
                },
            ]),
        )
        .with_text("Primarch of the Death Guard — At the beginning of your end step, you may pay {X}. If you do, create X 2/2 black Astartes Warrior creature tokens with menace. X can't be greater than the amount of life you lost this turn."),
    )
}
