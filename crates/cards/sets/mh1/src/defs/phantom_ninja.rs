use crate::ids::PHANTOM_NINJA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Phantom Ninja: This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTOM_NINJA,
        "Phantom Ninja",
        "{1}{U}{U}",
        &["Illusion", "Ninja"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
