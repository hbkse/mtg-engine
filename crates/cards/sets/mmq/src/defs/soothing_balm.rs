use crate::ids::SOOTHING_BALM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Soothing Balm: Target player gains 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOOTHING_BALM, "Soothing Balm", "{1}{W}").spell(
        vec![TargetSpec::player()],
        Effect::GainLife {
            player: PlayerRef::Target(0),
            amount: Amount::Fixed(5),
        },
    )
}
