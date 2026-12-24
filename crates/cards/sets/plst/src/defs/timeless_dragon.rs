use crate::ids::TIMELESS_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Timeless Dragon: Flying
// Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put it into your hand, then shuffle.)
// Eternalize {2}{W}{W} ({2}{W}{W}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Dragon with no mana cost. Eternalize only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIMELESS_DRAGON,
        "Timeless Dragon",
        "{3}{W}{W}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::typecycling("Plains", "{2}"))
    .with_ability(Ability::eternalize("{2}{W}{W}"))
}
