use crate::ids::BEDHEAD_BEASTIE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Bedhead Beastie: Menace (This creature can't be blocked except by two or more creatures.)
// Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEDHEAD_BEASTIE,
        "Bedhead Beastie",
        "{4}{R}{R}",
        &["Beast"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::typecycling("Mountain", "{2}"))
}
