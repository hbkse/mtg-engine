use crate::helpers::*;
use crate::ids::CHAMPIONS_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mechanics::level_up::level;
use mtg_engine_core::target::ObjectFilter;

// Champion's Drake: Flying
// This creature gets +3/+3 as long as you control a creature with three or more level counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAMPIONS_DRAKE,
        "Champion's Drake",
        "{1}{U}",
        &["Drake"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 122.1: three or more level counters on one creature.
    .with_ability(Ability::as_long_as(
        you_control_one(ObjectFilter::creature().with_counters_at_least(level(), 3)),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(3),
        },
    ))
}
