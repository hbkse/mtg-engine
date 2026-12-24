use crate::ids::FILIGREE_FAMILIAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Filigree Familiar: When this creature enters, you gain 2 life.
// When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FILIGREE_FAMILIAR,
        "Filigree Familiar",
        "{3}",
        &["Fox"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::gain_life(2))
            .with_text("When this creature enters, you gain 2 life."),
    )
    .with_ability(
        Ability::when_dies(Effect::draw(1)).with_text("When this creature dies, draw a card."),
    )
}
