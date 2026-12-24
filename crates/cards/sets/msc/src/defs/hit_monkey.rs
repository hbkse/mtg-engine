use crate::ids::HIT_MONKEY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hit-Monkey: This spell can't be countered.
// Reach, vigilance, deathtouch, hexproof, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIT_MONKEY,
        "Hit-Monkey",
        "{3}{G}",
        &["Monkey", "Assassin"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[
        Keyword::Reach,
        Keyword::Vigilance,
        Keyword::Deathtouch,
        Keyword::Hexproof,
        Keyword::Haste,
    ])
}
