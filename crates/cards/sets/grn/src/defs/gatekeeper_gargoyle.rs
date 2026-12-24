use crate::helpers::*;
use crate::ids::GATEKEEPER_GARGOYLE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Gatekeeper Gargoyle: Flying
// This creature enters with a +1/+1 counter on it for each Gate you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GATEKEEPER_GARGOYLE,
        "Gatekeeper Gargoyle",
        "{6}",
        &["Gargoyle"],
        3,
        3,
    )
    .also_type(mtg_engine_core::card::CardType::Artifact)
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: count(ObjectFilter::permanent().you_control().subtype("Gate")),
        condition: None,
    }))
}
