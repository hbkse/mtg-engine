use crate::helpers::*;
use crate::ids::FERAL_HYDRA;
use mtg_engine_core::ability::{Ability, Activator, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Feral Hydra: This creature enters with X +1/+1 counters on it.
// {3}: Put a +1/+1 counter on this creature. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FERAL_HYDRA,
        "Feral Hydra",
        "{X}{G}",
        &["Hydra", "Beast"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        // Rule 602.1b: any player may activate it.
        Ability::activated(
            vec![mana("{3}")],
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .activated_by(Activator::AnyPlayer)
        .with_text(
            "{3}: Put a +1/+1 counter on this creature. Any player may activate this ability.",
        ),
    )
}
