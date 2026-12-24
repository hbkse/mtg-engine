use crate::ids::VINE_MARE;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Vine Mare: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// This creature can't be blocked by black creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VINE_MARE,
        "Vine Mare",
        "{2}{G}{G}",
        &["Elemental", "Horse"],
        5,
        3,
    )
    .with_keywords(&[Hexproof])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        // Rule 509.1b: a restriction on which creatures may block it.
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().color(Color::Black)),
    }))
}
