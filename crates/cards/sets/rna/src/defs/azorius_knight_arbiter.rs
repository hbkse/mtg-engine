use crate::ids::AZORIUS_KNIGHT_ARBITER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Azorius Knight-Arbiter: Vigilance
// This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZORIUS_KNIGHT_ARBITER,
        "Azorius Knight-Arbiter",
        "{3}{W}{U}",
        &["Human", "Knight"],
        2,
        5,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
