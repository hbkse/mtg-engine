use crate::helpers::*;
use crate::ids::AIRBORNE_AID;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Airborne Aid: Draw a card for each Bird on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AIRBORNE_AID, "Airborne Aid", "{3}{U}").spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: number_of("Bird"),
        },
    )
}
