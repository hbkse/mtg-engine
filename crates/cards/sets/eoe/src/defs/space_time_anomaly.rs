use crate::ids::SPACE_TIME_ANOMALY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Space-Time Anomaly: Target player mills cards equal to your life total.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPACE_TIME_ANOMALY, "Space-Time Anomaly", "{2}{W}{U}").spell(
        vec![TargetSpec::player()],
        Effect::Mill {
            player: PlayerRef::Target(0),
            count: Amount::LifeOf(PlayerRef::Controller),
        },
    )
}
