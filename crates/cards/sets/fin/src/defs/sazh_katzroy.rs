use crate::helpers::*;
use crate::ids::SAZH_KATZROY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Sazh Katzroy: When Sazh Katzroy enters, you may search your library for a Bird or basic land card, reveal it, put it into your hand, then shuffle.
// Whenever Sazh Katzroy attacks, put a +1/+1 counter on target creature, then double the number of +1/+1 counters on that creature.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        SAZH_KATZROY,
        "Sazh Katzroy",
        "{3}{G}",
        &["Human", "Pilot"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(ObjectFilter::card_in_library().any_of(vec![ any().subtype("Bird"), any().with_type(CardType::Land).supertype(Supertype::Basic), ]), 1, CardDestination::Hand)),
            },
        )
        .with_text("When Sazh Katzroy enters, you may search your library for a Bird or basic land card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
                Effect::DoubleCounters {
                    on: Objects::Target(0),
                    counter: Some(CounterKind::PlusOnePlusOne),
                },
            ]),
        )
        .with_text("Whenever Sazh Katzroy attacks, put a +1/+1 counter on target creature, then double the number of +1/+1 counters on that creature."),
    )
}
