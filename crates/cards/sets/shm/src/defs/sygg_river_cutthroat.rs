use crate::ids::SYGG_RIVER_CUTTHROAT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::turn::Step;

// Sygg, River Cutthroat: At the beginning of each end step, if an opponent lost 3 or more life this turn, you may draw a card. (Damage causes loss of life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYGG_RIVER_CUTTHROAT,
        "Sygg, River Cutthroat",
        "{U/B}{U/B}",
        &["Merfolk", "Rogue"],
        1,
        3,
    )
    .legendary()
    // Rule 603.4: an intervening "if", checked as the end step begins and on
    // resolution.
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::AmountAtLeast {
                amount: Amount::SumEvents {
                    event: EventFilter::life_lost(Who::Opponent),
                    window: Window::ThisTurn,
                },
                n: 3,
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("At the beginning of each end step, if an opponent lost 3 or more life this turn, you may draw a card."),
    )
}
