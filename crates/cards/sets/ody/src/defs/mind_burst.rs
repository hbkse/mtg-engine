use crate::helpers::*;
use crate::ids::MIND_BURST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mind Burst: Target player discards X cards, where X is one plus the number of cards named Mind Burst in all graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_BURST, "Mind Burst", "{1}{B}").spell(
        vec![TargetSpec::player()],
        Effect::Discard {
            player: PlayerRef::Target(0),
            count: Some(Amount::Plus(Box::new(named_in_graveyards("Mind Burst")), 1)),
        },
    )
}
