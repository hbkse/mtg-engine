use crate::helpers::*;
use crate::ids::STUPOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Stupor: Target opponent discards a card at random, then discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STUPOR, "Stupor", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::DiscardAtRandom {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
            discard_for(1, PlayerRef::Target(0)),
        ]),
    )
}
