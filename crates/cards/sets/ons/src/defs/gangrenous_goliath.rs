use crate::helpers::*;
use crate::ids::GANGRENOUS_GOLIATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Gangrenous Goliath: Tap three untapped Clerics you control: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GANGRENOUS_GOLIATH,
        "Gangrenous Goliath",
        "{3}{B}{B}",
        &["Zombie", "Giant"],
        4,
        4,
    )
    .with_ability(graveyard_ability(
        vec![Cost::tap_matching(of_type("Cleric").you_control(), 3)],
        Effect::ReturnToHand(Objects::This),
        None,
        "Tap three untapped Clerics you control: Return this card from your graveyard to your hand.",
    ))
}
