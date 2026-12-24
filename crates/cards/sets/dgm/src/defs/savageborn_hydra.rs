use crate::helpers::*;
use crate::ids::SAVAGEBORN_HYDRA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Savageborn Hydra: Double strike
// This creature enters with X +1/+1 counters on it.
// {1}{R/G}: Put a +1/+1 counter on this creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAVAGEBORN_HYDRA,
        "Savageborn Hydra",
        "{X}{R}{G}",
        &["Hydra"],
        0,
        0,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R/G}")],
            vec![],
            plus_one_counter(Objects::This),
        )
        .activate_only_as_sorcery()
        .with_text("{1}{R/G}: Put a +1/+1 counter on this creature. Activate only as a sorcery."),
    )
}
