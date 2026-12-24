use crate::ids::FATIGUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Fatigue: Target player skips their next draw step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FATIGUE, "Fatigue", "{1}{U}").spell(
        vec![TargetSpec::player()],
        Effect::SkipNextStep {
            player: PlayerRef::Target(0),
            step: Step::Draw,
        },
    )
}
