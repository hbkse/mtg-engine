use crate::ids::TAH_CROP_SKIRMISHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Tah-Crop Skirmisher: Embalm {3}{U} ({3}{U}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Snake Warrior with no mana cost. Embalm only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAH_CROP_SKIRMISHER,
        "Tah-Crop Skirmisher",
        "{1}{U}",
        &["Snake", "Warrior"],
        2,
        1,
    )
    .with_ability(Ability::embalm("{3}{U}"))
}
