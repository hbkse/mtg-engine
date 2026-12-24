use crate::ids::SCRYB_SPRITES;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Scryb Sprites: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCRYB_SPRITES, "Scryb Sprites", "{G}", &["Faerie"], 1, 1)
        .with_keywords(&[Flying])
}
