use crate::ids::DAUTHI_HORROR;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Dauthi Horror: Shadow (This creature can block or be blocked by only creatures with shadow.)
// This creature can't be blocked by white creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUTHI_HORROR,
        "Dauthi Horror",
        "{1}{B}",
        &["Dauthi", "Horror"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().color(Color::White)),
    }))
}
