use crate::helpers::*;
use crate::ids::FIREWING_PHOENIX;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Firewing Phoenix: Flying
// {1}{R}{R}{R}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIREWING_PHOENIX,
        "Firewing Phoenix",
        "{3}{R}",
        &["Phoenix"],
        4,
        2,
    )
    .with_keywords(&[Flying])
    // Rule 113.6: the ability works from the graveyard.
    .with_ability(graveyard_ability(
        vec![mana("{1}{R}{R}{R}")],
        Effect::ReturnToHand(Objects::This),
        None,
        "{1}{R}{R}{R}: Return this card from your graveyard to your hand.",
    ))
}
