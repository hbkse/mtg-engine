use crate::helpers::*;
use crate::ids::PROJECT_DEATHLOK_SOLDIER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Project Deathlok Soldier: {2}{B}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROJECT_DEATHLOK_SOLDIER,
        "Project Deathlok Soldier",
        "{B}",
        &["Zombie", "Soldier"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(graveyard_ability(
        vec![mana("{2}{B}")],
        Effect::ReturnToHand(Objects::This),
        None,
        "{2}{B}: Return this card from your graveyard to your hand.",
    ))
}
