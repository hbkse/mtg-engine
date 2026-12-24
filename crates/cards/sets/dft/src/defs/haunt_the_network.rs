use crate::helpers::*;
use crate::ids::HAUNT_THE_NETWORK;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Haunt the Network: Choose target opponent. Create two 1/1 colorless Thopter artifact creature tokens with flying. Then the chosen player loses X life and you gain X life, where X is the number of artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HAUNT_THE_NETWORK, "Haunt the Network", "{3}{U}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::create_tokens(token("dft", token_ids::THOPTER_1_1_COLORLESS), 2),
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: artifacts_you_control(),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: artifacts_you_control(),
            },
        ]),
    )
}
