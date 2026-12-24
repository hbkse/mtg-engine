use crate::helpers::*;
use crate::ids::HAWKEYE_TRICK_SHOT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hawkeye, Trick Shot: Reach, first strike
// Whenever Hawkeye or another Hero you control enters, it deals damage equal to the number of Heroes you control to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAWKEYE_TRICK_SHOT, "Hawkeye, Trick Shot", "{3}{R}", &["Human", "Archer", "Hero"], 3, 4)
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Hero").you_control(),
            ])),
            vec![TargetSpec::any_target()],
            // "It": the permanent that entered deals the damage.
            Effect::DealDamage {
                from: Objects::Triggering,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::permanent().subtype("Hero").you_control()),
            },
        )
        .with_text("Whenever Hawkeye or another Hero you control enters, it deals damage equal to the number of Heroes you control to any target."),
    )
}
