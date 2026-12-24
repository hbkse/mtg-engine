use crate::ids::OKETRAS_ATTENDANT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Oketra's Attendant: Flying
// Cycling {2} ({2}, Discard this card: Draw a card.)
// Embalm {3}{W}{W} ({3}{W}{W}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Bird Soldier with no mana cost. Embalm only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OKETRAS_ATTENDANT,
        "Oketra's Attendant",
        "{3}{W}{W}",
        &["Bird", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::cycling("{2}"))
    .with_ability(Ability::embalm("{3}{W}{W}"))
}
