use crate::helpers::*;
use crate::ids::SKULLSCORCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Skullscorch: Target player discards two cards at random unless that player has Skullscorch deal 4 damage to them.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SKULLSCORCH, "Skullscorch", "{R}{R}").spell(
        vec![TargetSpec::player()],
        unless_damaged(
            PlayerRef::Target(0),
            4,
            Effect::DiscardAtRandom {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            }
            .worded("Discard two cards at random"),
        ),
    )
}
