use crate::helpers::*;
use crate::ids::BURDEN_OF_GREED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Burden of Greed: Target player loses 1 life for each tapped artifact they control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BURDEN_OF_GREED, "Burden of Greed", "{3}{B}").spell(
        vec![TargetSpec::player()],
        Effect::LoseLife {
            player: PlayerRef::Target(0),
            amount: count(artifact().tapped(true).controlled_by_target(0)),
        },
    )
}
