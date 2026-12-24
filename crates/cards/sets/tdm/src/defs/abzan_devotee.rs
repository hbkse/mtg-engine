use crate::helpers::*;
use crate::ids::ABZAN_DEVOTEE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::*;

// Abzan Devotee: {1}: Add {W}, {B}, or {G}. Activate only once each turn.
// {2}{B}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABZAN_DEVOTEE,
        "Abzan Devotee",
        "{1}{B}",
        &["Dog", "Cleric"],
        2,
        1,
    )
    .with_ability(devotee_mana([White, Black, Green]))
    .with_ability(graveyard_ability(
        vec![mana("{2}{B}")],
        Effect::ReturnToHand(Objects::This),
        None,
        "{2}{B}: Return this card from your graveyard to your hand.",
    ))
}
