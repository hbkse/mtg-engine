use crate::helpers::*;
use crate::ids::MOSSBORN_HYDRA;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Mossborn Hydra: Trample. This creature enters with a +1/+1 counter on it. Landfall — Whenever a land you control enters, double the number of +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOSSBORN_HYDRA,
        "Mossborn Hydra",
        "{2}{G}",
        &["Elemental", "Hydra"],
        0,
        0,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(Ability::triggered(
        landfall(),
        vec![],
        Effect::DoubleCounters {
            on: Objects::This,
            counter: Some(CounterKind::PlusOnePlusOne),
        },
    ).with_text("Landfall — Whenever a land you control enters, double the number of +1/+1 counters on this creature."))
}
