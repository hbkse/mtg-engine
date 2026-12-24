use crate::ids::GRISLY_TRANSFORMATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Grisly Transformation: Enchant creature
// When this Aura enters, draw a card.
// Enchanted creature has intimidate. (It can't be blocked except by artifact creatures and/or creatures that share a color with it.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GRISLY_TRANSFORMATION,
        "Grisly Transformation",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::Intimidate,
    ))
}
