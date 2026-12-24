use crate::ids::INESCAPABLE_BRUTE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Inescapable Brute: Wither (This deals damage to creatures in the form of -1/-1 counters.)
// This creature must be blocked if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INESCAPABLE_BRUTE,
        "Inescapable Brute",
        "{5}{R}",
        &["Giant", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Wither])
    // Rule 509.1c.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::must_be_blocked_if_able(),
    }))
}
