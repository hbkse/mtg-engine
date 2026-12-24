use crate::ids::GORM_THE_GREAT;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Gorm the Great: Partner with Virtus the Veiled (When this creature enters, target player may put Virtus into their hand from their library, then shuffle.)
// Vigilance
// Gorm must be blocked if able, and Gorm must be blocked by two or more creatures if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GORM_THE_GREAT,
        "Gorm the Great",
        "{3}{G}",
        &["Giant", "Warrior"],
        2,
        7,
    )
    .legendary()
    // Rule 702.124j.
    .partner_with("Virtus the Veiled")
    .with_keywords(&[Keyword::Vigilance])
    // Rule 509.1c: two requirements; one creature that can block does.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::must_be_blocked_if_able(),
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MustBeBlockedByAtLeastIfAble(2),
    }))
}
