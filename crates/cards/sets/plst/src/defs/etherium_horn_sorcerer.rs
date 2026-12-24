use crate::helpers::*;
use crate::ids::ETHERIUM_HORN_SORCERER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Etherium-Horn Sorcerer: {1}{U}{R}: Return this creature to its owner's hand.
// Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETHERIUM_HORN_SORCERER,
        "Etherium-Horn Sorcerer",
        "{4}{U}{R}",
        &["Minotaur", "Wizard", "Sorcerer"],
        3,
        6,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}{R}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{1}{U}{R}: Return this creature to its owner's hand."),
    )
    .with_ability(Ability::cascade())
}
