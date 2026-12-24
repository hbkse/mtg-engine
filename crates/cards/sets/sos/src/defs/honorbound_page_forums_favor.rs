use crate::helpers::*;
use crate::ids::HONORBOUND_PAGE_FORUMS_FAVOR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Honorbound Page: First strike
// This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Forum's Favor: Target creature gets +1/+0 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HONORBOUND_PAGE_FORUMS_FAVOR,
        "Honorbound Page",
        "{3}{W}",
        &["Cat", "Cleric"],
        3,
        3,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::sorcery(HONORBOUND_PAGE_FORUMS_FAVOR, "Forum's Favor", "{W}").spell(
            vec![TargetSpec::creature()],
            pump_and_grant(0, 1, 0, Flying),
        ),
    )
}
