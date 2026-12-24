use crate::ids::MIND_TWIST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mind Twist: Target player discards X cards at random.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_TWIST, "Mind Twist", "{X}{B}").spell(
        vec![TargetSpec::player()],
        Effect::DiscardAtRandom {
            player: PlayerRef::Target(0),
            count: Amount::X,
        },
    )
}
