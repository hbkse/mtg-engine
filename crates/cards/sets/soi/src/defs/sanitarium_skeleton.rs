use crate::helpers::*;
use crate::ids::SANITARIUM_SKELETON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Sanitarium Skeleton: {2}{B}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANITARIUM_SKELETON,
        "Sanitarium Skeleton",
        "{B}",
        &["Skeleton"],
        1,
        2,
    )
    .with_ability(graveyard_ability(
        vec![mana("{2}{B}")],
        Effect::ReturnToHand(Objects::This),
        None,
        "{2}{B}: Return this card from your graveyard to your hand.",
    ))
}
