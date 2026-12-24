use crate::ids::AVEN_INITIATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Aven Initiate: Flying
// Embalm {6}{U} ({6}{U}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Bird Warrior with no mana cost. Embalm only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_INITIATE,
        "Aven Initiate",
        "{3}{U}",
        &["Bird", "Warrior"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::embalm("{6}{U}"))
}
