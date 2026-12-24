use crate::helpers::*;
use crate::ids::EXOTIC_DISEASE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Exotic Disease: Domain — Target player loses X life and you gain X life, where X is the number of basic land types among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXOTIC_DISEASE, "Exotic Disease", "{4}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: domain(),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: domain(),
            },
        ]),
    )
}
