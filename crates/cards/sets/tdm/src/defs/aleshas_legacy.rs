use crate::helpers::*;
use crate::ids::ALESHAS_LEGACY;
use mtg_engine_core::ability::Keyword::{Deathtouch, Indestructible};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Alesha's Legacy: Target creature you control gains deathtouch and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ALESHAS_LEGACY, "Alesha's Legacy", "{1}{B}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Deathtouch),
            Effect::gain_keyword(Objects::Target(0), Indestructible),
        ]),
    )
}
