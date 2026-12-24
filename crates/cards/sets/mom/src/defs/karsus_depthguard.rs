use crate::helpers::*;
use crate::ids::KARSUS_DEPTHGUARD;
use mtg_engine_core::ability::{Keyword::Defender, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Karsus Depthguard: Defender
// As long as this creature's power is 5 or greater, it can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARSUS_DEPTHGUARD,
        "Karsus Depthguard",
        "{2}{R}",
        &["Lizard", "Warrior"],
        4,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().min_power(5),
        },
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
