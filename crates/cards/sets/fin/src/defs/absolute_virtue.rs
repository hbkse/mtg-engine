use crate::ids::ABSOLUTE_VIRTUE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, Predicate};

// Absolute Virtue: This spell can't be countered.
// Flying
// You have protection from each of your opponents. (You can't be dealt damage, enchanted, or targeted by anything controlled by your opponents.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABSOLUTE_VIRTUE,
        "Absolute Virtue",
        "{6}{W}{U}",
        &["Avatar", "Warrior"],
        8,
        8,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Keyword::Flying])
    // Rule 702.16k: a player with protection from each of their opponents.
    .with_ability(Ability::Static(StaticAbility::you_have(
        Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any)
                .with(Predicate::Controller(ControllerFilter::Opponent)),
        ),
    )))
}
