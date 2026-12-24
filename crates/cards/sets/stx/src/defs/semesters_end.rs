use crate::ids::SEMESTERS_END;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Semester's End: Exile any number of target creatures and/or planeswalkers you control. At the beginning of the next end step, return each of them to the battlefield under its owner's control. Each of them enters with an additional +1/+1 counter on it if it's a creature and an additional loyalty counter on it if it's a planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEMESTERS_END, "Semester's End", "{3}{W}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::creature()
                    .with_type(CardType::Planeswalker)
                    .you_control(),
            )
            .any_number(),
        ],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget).named("exiled"),
            // Rule 603.7c: the delayed ability refers to the cards just exiled.
            Effect::delayed(
                DelayedAt::NextEndStep,
                Effect::seq(vec![
                    Effect::EntersWithCounters {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::creature(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    },
                    Effect::EntersWithCounters {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::permanent().with_type(CardType::Planeswalker),
                        counter: CounterKind::Loyalty,
                        count: Amount::Fixed(1),
                    },
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ]),
            ),
        ]),
    )
}
