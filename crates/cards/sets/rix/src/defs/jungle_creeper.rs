use crate::helpers::*;
use crate::ids::JUNGLE_CREEPER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Jungle Creeper: {3}{B}{G}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUNGLE_CREEPER,
        "Jungle Creeper",
        "{1}{B}{G}",
        &["Elemental"],
        3,
        3,
    )
    .with_ability(
        from_graveyard(
            vec![mana("{3}{B}{G}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
            false,
        )
        .with_text("{3}{B}{G}: Return this card from your graveyard to your hand."),
    )
}
