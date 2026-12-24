use crate::ids::THALAKOS_SCOUT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Thalakos Scout: Shadow (This creature can block or be blocked by only creatures with shadow.)
// Discard a card: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THALAKOS_SCOUT,
        "Thalakos Scout",
        "{2}{U}",
        &["Thalakos", "Soldier", "Scout"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Discard a card: Return this creature to its owner's hand."),
    )
}
