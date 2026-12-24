use crate::ids::LORD_MAGNUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Lord Magnus: First strike
// Creatures with plainswalk can be blocked as though they didn't have plainswalk.
// Creatures with forestwalk can be blocked as though they didn't have forestwalk.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORD_MAGNUS,
        "Lord Magnus",
        "{3}{G}{W}{W}",
        &["Human", "Druid"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::Static(
        Restriction::can_be_blocked_as_though_without(Keyword::Plainswalk),
    ))
    .with_ability(Ability::Static(
        Restriction::can_be_blocked_as_though_without(Keyword::Forestwalk),
    ))
}
