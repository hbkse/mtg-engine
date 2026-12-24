use crate::helpers::*;
use crate::ids::INFERNO_PROJECT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
// Inferno Project: Trample
// This creature enters with X +1/+1 counters on it, where X is the total mana value of instant and sorcery cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INFERNO_PROJECT,
        "Inferno Project",
        "{6}{R}",
        &["Elemental"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Aggregate {
            over: Objects::Matching(instant_or_sorcery_in_your_graveyard()),
            what: Aggregate::TotalManaValue,
        },
        condition: None,
    }))
}
