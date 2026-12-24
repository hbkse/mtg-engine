use crate::helpers::*;
use crate::ids::RAMPAGING_MONUMENT;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Rampaging Monument: Trample
// This creature enters with three +1/+1 counters on it.
// Whenever you cast a multicolored spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMPAGING_MONUMENT,
        "Rampaging Monument",
        "{4}",
        &["Cleric"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().multicolored()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you cast a multicolored spell, put a +1/+1 counter on this creature."),
    )
}
