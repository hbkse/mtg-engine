use crate::ids::VITALIZING_CASCADE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Vitalizing Cascade: You gain X plus 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VITALIZING_CASCADE, "Vitalizing Cascade", "{X}{G}{W}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Plus(Box::new(Amount::X), 3),
        },
    )
}
