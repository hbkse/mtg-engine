use crate::ids::MIND_SCULPT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mind Sculpt: Target opponent mills seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_SCULPT, "Mind Sculpt", "{1}{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::Mill {
            player: PlayerRef::Target(0),
            count: Amount::Fixed(7),
        },
    )
}
