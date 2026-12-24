use crate::ids::SHANNA_PURIFYING_BLADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::{Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::turn::Step;

// Shanna, Purifying Blade: Lifelink
// At the beginning of your end step, you may pay {X}. If you do, draw X cards. X can't be greater than the amount of life you gained this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHANNA_PURIFYING_BLADE,
        "Shanna, Purifying Blade",
        "{G}{W}{U}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::ChooseNumber {
                    min: 0,
                    max: Some(Amount::SumEvents {
                        event: EventFilter::life_gained(Who::You),
                        window: Window::ThisTurn,
                    }),
                },
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::ManaAmount {
                        amount: Amount::ChosenNumber,
                    },
                    then: Some(Box::new(Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::ChosenNumber,
                    })),
                    otherwise: None,
                },
            ]),
        )
        .with_text("At the beginning of your end step, you may pay {X}. If you do, draw X cards. X can't be greater than the amount of life you gained this turn."),
    )
}
