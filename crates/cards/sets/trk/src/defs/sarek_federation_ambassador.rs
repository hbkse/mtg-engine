use crate::helpers::*;
use crate::ids::SAREK_FEDERATION_AMBASSADOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::turn::Step;

// Sarek, Federation Ambassador: Federation — At the beginning of combat on your turn, draw a card for every five creature types among non-Borg creatures you control. If you draw three or more cards this way, put two +1/+1 counters on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAREK_FEDERATION_AMBASSADOR,
        "Sarek, Federation Ambassador",
        "{1}{G}{W}{U}",
        &["Vulcan", "Advisor"],
        0,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::DividedBy {
                        of: Box::new(Amount::Aggregate {
                            over: Objects::Matching(creatures_you_control().not_subtype("Borg")),
                            what: Aggregate::DistinctSubtypes(CardType::Creature),
                        }),
                        divisor: 5,
                        round_up: false,
                    },
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::CountEvents {
                            event: EventFilter::drew(Who::You),
                            window: Window::ThisResolution,
                        },
                        n: 3,
                    },
                    Effect::PutCounters {
                        on: Objects::Matching(creatures_you_control()),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(2),
                    },
                ),
            ]),
        )
        .with_text("Federation — At the beginning of combat on your turn, draw a card for every five creature types among non-Borg creatures you control. If you draw three or more cards this way, put two +1/+1 counters on each creature you control."),
    )
}
