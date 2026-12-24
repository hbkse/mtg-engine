use crate::ids::LICHENTHROPE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Lichenthrope: If damage would be dealt to this creature, put that many -1/-1 counters on it instead.
// At the beginning of your upkeep, remove a -1/-1 counter from this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LICHENTHROPE,
        "Lichenthrope",
        "{3}{G}{G}",
        &["Plant", "Fungus"],
        5,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::damage_dealt(
            ObjectFilter::in_zone(FilterZone::Any),
            Some(ObjectFilter::attached_self()),
            None,
        ),
        instead: Instead::Effect(Box::new(Effect::PutCounters {
            on: Objects::This,
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::EventAmount,
        })),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, remove a -1/-1 counter from this creature."),
    )
}
