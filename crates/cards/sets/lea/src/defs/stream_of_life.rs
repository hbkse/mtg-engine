use crate::ids::STREAM_OF_LIFE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Stream of Life: Target player gains X life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STREAM_OF_LIFE, "Stream of Life", "{X}{G}").spell(
        vec![TargetSpec::player()],
        Effect::GainLife {
            player: PlayerRef::Target(0),
            amount: Amount::X,
        },
    )
}
