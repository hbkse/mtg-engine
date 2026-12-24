use crate::helpers::*;
use crate::ids::APOSTLE_OF_INVASION;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Apostle of Invasion: Flying
// Corrupted — As long as an opponent has three or more poison counters, this creature has double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APOSTLE_OF_INVASION,
        "Apostle of Invasion",
        "{4}{W}{W}",
        &["Phyrexian", "Angel"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(self_static(
        corrupted(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
        },
    ))
}
