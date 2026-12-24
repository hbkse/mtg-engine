use crate::helpers::*;
use crate::ids::CLEOPATRA_EXILED_PHARAOH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Cleopatra, Exiled Pharaoh: Allies — At the beginning of your end step, put a +1/+1 counter on each of up to two other target legendary creatures.
// Betrayal — Whenever a legendary creature with counters on it dies, draw a card for each counter on it. You lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLEOPATRA_EXILED_PHARAOH, "Cleopatra, Exiled Pharaoh", "{2}{B}{G}", &["Human", "Noble"], 2, 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::You),
                vec![
                    TargetSpec::object(
                        ObjectFilter::creature()
                            .supertype(Supertype::Legendary)
                            .other(),
                    )
                    .up_to(Amount::Fixed(2)),
                ],
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Allies — At the beginning of your end step, put a +1/+1 counter on each of up to two other target legendary creatures."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(
                    ObjectFilter::creature()
                        .supertype(Supertype::Legendary)
                        .with_any_counter(),
                ),
                vec![],
                Effect::seq(vec![
                    // Counters of every kind, as it last existed (608.2h).
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::TotalCounters,
                        },
                    },
                    lose(2, PlayerRef::Controller),
                ]),
            )
            .with_text("Betrayal — Whenever a legendary creature with counters on it dies, draw a card for each counter on it. You lose 2 life."),
        )
}
