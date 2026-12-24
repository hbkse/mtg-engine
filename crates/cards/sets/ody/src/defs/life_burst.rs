use crate::helpers::*;
use crate::ids::LIFE_BURST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Life Burst: Target player gains 4 life, then gains 4 life for each card named Life Burst in each graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIFE_BURST, "Life Burst", "{1}{W}")
        // Two gains of life, the second counted after the first (608.2c).
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::GainLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(4),
                },
                Effect::GainLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Scaled(Box::new(named_in_graveyards("Life Burst")), 4),
                },
            ]),
        )
}
