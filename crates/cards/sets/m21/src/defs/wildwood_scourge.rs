use crate::helpers::*;
use crate::ids::WILDWOOD_SCOURGE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Wildwood Scourge: This creature enters with X +1/+1 counters on it. Whenever one or more +1/+1 counters are put on another non-Hydra creature you control, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDWOOD_SCOURGE,
        "Wildwood Scourge",
        "{X}{G}",
        &["Hydra"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(Ability::triggered(
        Trigger::counters_put(creatures_you_control().other().not_subtype("Hydra"), CounterKind::PlusOnePlusOne, Who::Any),
        vec![],
        Effect::plus_one_counters_on_self(1),
    ).with_text("Whenever one or more +1/+1 counters are put on another non-Hydra creature you control, put a +1/+1 counter on this creature."))
}
