use crate::helpers::*;
use crate::ids::INVADE_THE_CITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Invade the City: Amass Zombies X, where X is the number of instant and sorcery cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INVADE_THE_CITY, "Invade the City", "{1}{U}{R}").spell(
        vec![],
        Effect::amass(
            PlayerRef::Controller,
            "Zombie",
            count(instant_or_sorcery_in_your_graveyard()),
        ),
    )
}
