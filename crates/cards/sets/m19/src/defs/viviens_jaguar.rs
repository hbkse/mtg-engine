use crate::helpers::*;
use crate::ids::VIVIENS_JAGUAR;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Vivien's Jaguar: Reach (This creature can block creatures with flying.)
// {2}{G}: Return this card from your graveyard to your hand. Activate only if you control a Vivien planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIVIENS_JAGUAR,
        "Vivien's Jaguar",
        "{2}{G}",
        &["Cat", "Spirit"],
        3,
        2,
    )
    .with_keywords(&[Reach])
    .with_ability(graveyard_ability(
        vec![mana("{2}{G}")],
        Effect::ReturnToHand(Objects::This),
        Some(you_control_one(planeswalker().subtype("Vivien").you_control())),
        "{2}{G}: Return this card from your graveyard to your hand. Activate only if you control a Vivien planeswalker.",
    ))
}
