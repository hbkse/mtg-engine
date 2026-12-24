use crate::ids::INVISIBLE_STALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Invisible Stalker: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INVISIBLE_STALKER,
        "Invisible Stalker",
        "{1}{U}",
        &["Human", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Hexproof])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
