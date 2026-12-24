use crate::ids::DERANGED_ASSISTANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Deranged Assistant: {T}, Mill a card: Add {C}. (Activate only as an instant. To mill a card, put the top card of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DERANGED_ASSISTANT,
        "Deranged Assistant",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        // Rule 605.1a: a cost that moves a card from a library: not a mana
        // ability, so it uses the stack.
        Ability::activated(
            vec![Cost::Tap, Cost::Mill(1)],
            vec![],
            Effect::add_mana(ManaType::Colorless),
        )
        .with_text("{T}, Mill a card: Add {C}."),
    )
}
