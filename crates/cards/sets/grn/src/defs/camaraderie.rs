use crate::helpers::*;
use crate::ids::CAMARADERIE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Camaraderie: You gain X life and draw X cards, where X is the number of creatures you control. Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    let x = || count(creatures_you_control());
    CardDefinition::sorcery(CAMARADERIE, "Camaraderie", "{4}{G}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: x(),
            },
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: x(),
            },
            // Only the creatures there as it resolves (ruling).
            pump_team(1, 1),
        ]),
    )
}
