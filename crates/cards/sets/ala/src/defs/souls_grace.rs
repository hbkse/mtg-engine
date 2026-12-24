use crate::ids::SOULS_GRACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Soul's Grace: You gain life equal to target creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOULS_GRACE, "Soul's Grace", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
        },
    )
}
