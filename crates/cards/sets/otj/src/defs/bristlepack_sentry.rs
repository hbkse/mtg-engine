use crate::helpers::*;
use crate::ids::BRISTLEPACK_SENTRY;
use mtg_engine_core::ability::{Keyword::Defender, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bristlepack Sentry: Defender
// As long as you control a creature with power 4 or greater, this creature can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRISTLEPACK_SENTRY,
        "Bristlepack Sentry",
        "{1}{G}",
        &["Plant", "Wolf"],
        3,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(self_static(
        you_control_one(creatures_you_control().min_power(4)),
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
