use crate::ids::DOGGED_DETECTIVE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Dogged Detective: When this creature enters, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
// Whenever an opponent draws their second card each turn, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOGGED_DETECTIVE,
        "Dogged Detective",
        "{1}{B}",
        &["Human", "Rogue"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::surveil(2)).with_text("When this creature enters, surveil 2."),
    )
    .with_ability(
        // Rule 113.6k: it works only from the graveyard.
        Ability::triggered_from_graveyard(
            Trigger::draws(Who::Opponent, Some(2)),
            None,
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::This)),
            },
        )
        .with_text("Whenever an opponent draws their second card each turn, you may return this card from your graveyard to your hand."),
    )
}
