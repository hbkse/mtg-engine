use crate::helpers::*;
use crate::ids::SWARM_OF_BLOODFLIES;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Swarm of Bloodflies: Flying
// This creature enters with two +1/+1 counters on it.
// Whenever another creature dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWARM_OF_BLOODFLIES,
        "Swarm of Bloodflies",
        "{4}{B}",
        &["Insect"],
        0,
        0,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever another creature dies, put a +1/+1 counter on this creature."),
    )
}
