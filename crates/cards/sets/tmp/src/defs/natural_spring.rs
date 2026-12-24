use crate::ids::NATURAL_SPRING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Natural Spring: Target player gains 8 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NATURAL_SPRING, "Natural Spring", "{3}{G}{G}").spell(
        vec![TargetSpec::player()],
        Effect::GainLife {
            player: PlayerRef::Target(0),
            amount: Amount::Fixed(8),
        },
    )
}
