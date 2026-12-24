use crate::ids::TRUSTY_COMPANION;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Trusty Companion: Vigilance
// This creature can't attack alone.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRUSTY_COMPANION,
        "Trusty Companion",
        "{1}{W}",
        &["Hyena"],
        3,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_alone(),
    }))
}
