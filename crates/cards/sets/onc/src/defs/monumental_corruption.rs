use crate::helpers::*;
use crate::ids::MONUMENTAL_CORRUPTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Monumental Corruption: Target player draws X cards and loses X life, where X is the number of artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MONUMENTAL_CORRUPTION, "Monumental Corruption", "{3}{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::SetX(artifacts_you_control()),
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::X,
            },
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::X,
            },
        ]),
    )
}
