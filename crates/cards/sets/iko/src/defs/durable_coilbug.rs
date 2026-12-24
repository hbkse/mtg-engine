use crate::helpers::*;
use crate::ids::DURABLE_COILBUG;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Durable Coilbug: {4}{B}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DURABLE_COILBUG,
        "Durable Coilbug",
        "{1}{B}",
        &["Insect"],
        2,
        2,
    )
    .with_ability(
        from_graveyard(
            vec![mana("{4}{B}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
            false,
        )
        .with_text("{4}{B}: Return this card from your graveyard to your hand."),
    )
}
