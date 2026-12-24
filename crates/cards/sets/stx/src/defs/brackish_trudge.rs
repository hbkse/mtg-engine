use crate::helpers::*;
use crate::ids::BRACKISH_TRUDGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Brackish Trudge: This creature enters tapped.
// {1}{B}: Return this card from your graveyard to your hand. Activate only if you gained life this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRACKISH_TRUDGE,
        "Brackish Trudge",
        "{2}{B}",
        &["Fungus", "Beast"],
        4,
        2,
    )
    .with_ability(Ability::enters_tapped())
    .with_ability(graveyard_ability(
        vec![mana("{1}{B}")],
        Effect::ReturnToHand(Objects::This),
        Some(gained_life_this_turn()),
        "{1}{B}: Return this card from your graveyard to your hand. Activate only if you gained life this turn.",
    ))
}
