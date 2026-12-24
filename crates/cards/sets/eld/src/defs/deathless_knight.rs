use crate::ids::DEATHLESS_KNIGHT;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Deathless Knight: Haste
// When you gain life for the first time each turn, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHLESS_KNIGHT,
        "Deathless Knight",
        "{B/G}{B/G}{B/G}{B/G}",
        &["Skeleton", "Knight"],
        4,
        2,
    )
    .with_keywords(&[Haste])
    // Rule 113.6k: it works from the graveyard.
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::gains_life(Who::You, true),
            None,
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("When you gain life for the first time each turn, return this card from your graveyard to your hand."),
    )
}
