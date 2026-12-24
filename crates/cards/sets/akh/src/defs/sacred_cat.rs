use crate::ids::SACRED_CAT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Sacred Cat: Lifelink
// Embalm {W} ({W}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Cat with no mana cost. Embalm only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SACRED_CAT, "Sacred Cat", "{W}", &["Cat"], 1, 1)
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(Ability::embalm("{W}"))
}
