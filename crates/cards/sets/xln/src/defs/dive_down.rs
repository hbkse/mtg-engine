use crate::ids::DIVE_DOWN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dive Down: Target creature you control gets +0/+3 and gains hexproof until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIVE_DOWN, "Dive Down", "{U}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::pump(0, 0, 3),
            Effect::gain_keyword(Objects::Target(0), Hexproof),
        ]),
    )
}
