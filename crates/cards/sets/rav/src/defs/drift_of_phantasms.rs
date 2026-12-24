use crate::ids::DRIFT_OF_PHANTASMS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Drift of Phantasms: Defender (This creature can't attack.)
// Flying
// Transmute {1}{U}{U} ({1}{U}{U}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRIFT_OF_PHANTASMS,
        "Drift of Phantasms",
        "{2}{U}",
        &["Spirit"],
        0,
        5,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Flying])
    .with_ability(Ability::transmute("{1}{U}{U}"))
}
