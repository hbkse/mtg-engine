use crate::helpers::*;
use crate::ids::VOLATILE_CHIMERA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Volatile Chimera: Before you shuffle your deck to start the game, you may reveal this card from your deck and exile three or more creature cards you drafted that aren't in your deck.
// {1}{R}: Choose a card at random you exiled with cards named Volatile Chimera. This creature becomes a copy of that card, except it has this ability.
pub fn card() -> CardDefinition {
    // No card was drafted, so none is exiled "before you shuffle your deck to
    // start the game".
    CardDefinition::creature(
        VOLATILE_CHIMERA,
        "Volatile Chimera",
        "{2}{R}",
        &["Elemental", "Chimera"],
        3,
        2,
    )
    .with_ability(refers_to_the_draft())
    .with_ability(
        // No card was exiled before the game, so none is chosen and it becomes
        // a copy of nothing.
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::seq(vec![]))
            .with_text("{1}{R}: Choose a card at random you exiled with cards named Volatile Chimera. This creature becomes a copy of that card, except it has this ability."),
    )
}
