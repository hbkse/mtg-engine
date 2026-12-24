use crate::helpers::*;
use crate::ids::MERCHANT_OF_MANY_HATS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Merchant of Many Hats: {2}{B}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERCHANT_OF_MANY_HATS,
        "Merchant of Many Hats",
        "{1}{B}",
        &["Human", "Peasant", "Ally"],
        2,
        2,
    )
    .with_ability(graveyard_ability(
        vec![mana("{2}{B}")],
        Effect::ReturnToHand(Objects::This),
        None,
        "{2}{B}: Return this card from your graveyard to your hand.",
    ))
}
