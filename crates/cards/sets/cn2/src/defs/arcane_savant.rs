use crate::helpers::*;
use crate::ids::ARCANE_SAVANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Arcane Savant: Before you shuffle your deck to start the game, you may reveal this card from your deck and exile an instant or sorcery card you drafted that isn't in your deck.
// When this creature enters, copy a card you exiled with cards named Arcane Savant. You may cast the copy without paying its mana cost.
pub fn card() -> CardDefinition {
    // No card was drafted, so none is exiled "before you shuffle your deck to
    // start the game".
    CardDefinition::creature(
        ARCANE_SAVANT,
        "Arcane Savant",
        "{3}{U}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .with_ability(refers_to_the_draft())
    .with_ability(
        // No card was exiled before the game, so there's nothing to copy.
        Ability::when_enters(Effect::seq(vec![])).with_text("When this creature enters, copy a card you exiled with cards named Arcane Savant. You may cast the copy without paying its mana cost."),
    )
}
