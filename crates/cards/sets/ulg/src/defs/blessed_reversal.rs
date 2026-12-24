use crate::helpers::*;
use crate::ids::BLESSED_REVERSAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Blessed Reversal: You gain 3 life for each creature attacking you.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLESSED_REVERSAL, "Blessed Reversal", "{1}{W}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            // Rule 508.1b: attacking you, not a planeswalker you control.
            amount: Amount::Scaled(
                Box::new(count(
                    ObjectFilter::creature().attacking_player(ControllerFilter::You),
                )),
                3,
            ),
        },
    )
}
