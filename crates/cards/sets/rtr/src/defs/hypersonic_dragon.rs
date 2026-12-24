use crate::ids::HYPERSONIC_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Hypersonic Dragon: Flying, haste
// You may cast sorcery spells as though they had flash. (You may cast them any time you could cast an instant.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HYPERSONIC_DRAGON,
        "Hypersonic Dragon",
        "{3}{U}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::spell().with_type(CardType::Sorcery),
    }))
}
