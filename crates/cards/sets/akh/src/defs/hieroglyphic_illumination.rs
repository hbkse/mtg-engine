use crate::ids::HIEROGLYPHIC_ILLUMINATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Hieroglyphic Illumination: Draw two cards.
// Cycling {U} ({U}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        HIEROGLYPHIC_ILLUMINATION,
        "Hieroglyphic Illumination",
        "{3}{U}",
    )
    .spell(vec![], Effect::draw(2))
    .with_ability(Ability::cycling("{U}"))
}
