use crate::ids::SQUEE_GOBLIN_NABOB;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Squee, Goblin Nabob: At the beginning of your upkeep, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SQUEE_GOBLIN_NABOB,
        "Squee, Goblin Nabob",
        "{2}{R}",
        &["Goblin"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        // Rule 113.6j: it triggers only while this card is in the graveyard.
        Ability::triggered_from_graveyard(
            Trigger::your_upkeep(),
            None,
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::This)),
            },
        )
        .with_text("At the beginning of your upkeep, you may return this card from your graveyard to your hand."),
    )
}
