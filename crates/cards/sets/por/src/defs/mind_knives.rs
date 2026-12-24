use crate::ids::MIND_KNIVES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mind Knives: Target opponent discards a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_KNIVES, "Mind Knives", "{1}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::DiscardAtRandom {
            player: PlayerRef::Target(0),
            count: Amount::Fixed(1),
        },
    )
}
