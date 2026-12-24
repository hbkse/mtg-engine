use crate::helpers::*;
use crate::ids::LORANS_ESCAPE;
use mtg_engine_core::ability::Keyword::{Hexproof, Indestructible};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Loran's Escape: Target artifact or creature gains hexproof and indestructible until end of turn. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LORANS_ESCAPE, "Loran's Escape", "{W}").spell(
        vec![TargetSpec::object(artifact_or_creature())],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Hexproof),
            Effect::gain_keyword(Objects::Target(0), Indestructible),
            Effect::scry(1),
        ]),
    )
}
