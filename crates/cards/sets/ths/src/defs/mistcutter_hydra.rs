use crate::ids::MISTCUTTER_HYDRA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mistcutter Hydra: This spell can't be countered.
// Haste, protection from blue
// This creature enters with X +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTCUTTER_HYDRA,
        "Mistcutter Hydra",
        "{X}{G}",
        &["Hydra"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue),
    ))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
}
