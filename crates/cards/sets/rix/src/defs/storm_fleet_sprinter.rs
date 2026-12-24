use crate::ids::STORM_FLEET_SPRINTER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Storm Fleet Sprinter: Haste
// This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORM_FLEET_SPRINTER,
        "Storm Fleet Sprinter",
        "{1}{U}{R}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
