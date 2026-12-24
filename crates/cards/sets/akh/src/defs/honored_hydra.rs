use crate::ids::HONORED_HYDRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Honored Hydra: Trample
// Embalm {3}{G} ({3}{G}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Snake Hydra with no mana cost. Embalm only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HONORED_HYDRA,
        "Honored Hydra",
        "{5}{G}",
        &["Snake", "Hydra"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::embalm("{3}{G}"))
}
