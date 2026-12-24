use crate::helpers::*;
use crate::ids::CROWNED_CERATOK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

// Crowned Ceratok: Trample
// Each creature you control with a +1/+1 counter on it has trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROWNED_CERATOK,
        "Crowned Ceratok",
        "{3}{G}",
        &["Rhino"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::grant(
        creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
        Keyword::Trample,
    ))
}
