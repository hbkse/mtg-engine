use crate::ids::SPIDER_UK;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Spider-UK: Web-slinging {2}{W} (You may cast this spell for {2}{W} if you also return a tapped creature you control to its owner's hand.)
// At the beginning of your end step, if two or more creatures entered the battlefield under your control this turn, you draw a card and gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_UK,
        "Spider-UK",
        "{3}{W}",
        &["Spider", "Human", "Hero"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::web_slinging("{2}{W}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::You),
            Condition::AmountAtLeast {
                // Rule 110.2: under your control as they entered.
                amount: Amount::count_this_turn(
                    EventFilter::enters(ObjectFilter::creature()).by(Who::You),
                ),
                n: 2,
            },
            vec![],
            Effect::seq(vec![Effect::draw(1), Effect::gain_life(2)]),
        )
        .with_text("At the beginning of your end step, if two or more creatures entered the battlefield under your control this turn, you draw a card and gain 2 life."),
    )
}
