use crate::ids::UNWAVERING_INITIATE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Unwavering Initiate: Vigilance
// Embalm {4}{W} ({4}{W}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Human Warrior with no mana cost. Embalm only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNWAVERING_INITIATE,
        "Unwavering Initiate",
        "{2}{W}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::embalm("{4}{W}"))
}
