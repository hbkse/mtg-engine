use crate::helpers::*;
use crate::ids::AVEN_WARCRAFT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Aven Warcraft: Creatures you control get +0/+2 until end of turn.
// Threshold — If there are seven or more cards in your graveyard, choose a color. Creatures you control also gain protection from the chosen color until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AVEN_WARCRAFT, "Aven Warcraft", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            pump_team(0, 2),
            Effect::when(
                threshold(),
                gains_protection_from_chosen_color(Objects::Matching(creatures_you_control())),
            ),
        ]),
    )
}
