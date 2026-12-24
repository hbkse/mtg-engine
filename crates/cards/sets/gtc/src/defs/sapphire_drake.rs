use crate::helpers::*;
use crate::ids::SAPPHIRE_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

// Sapphire Drake: Flying
// Each creature you control with a +1/+1 counter on it has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAPPHIRE_DRAKE, "Sapphire Drake", "{5}{U}", &["Drake"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::grant(
            creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
            Keyword::Flying,
        ))
}
