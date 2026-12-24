use crate::ids::SPIKE_CANNIBAL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Spike Cannibal: This creature enters with a +1/+1 counter on it.
// When this creature enters, move all +1/+1 counters from all creatures onto it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIKE_CANNIBAL,
        "Spike Cannibal",
        "{1}{B}{B}",
        &["Spike"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::when_enters(Effect::MoveCounters {
            from: Objects::Matching(ObjectFilter::creature()),
            to: Objects::This,
            counter: Some(CounterKind::PlusOnePlusOne),
            count: None,
        })
        .with_text(
            "When this creature enters, move all +1/+1 counters from all creatures onto it.",
        ),
    )
}
