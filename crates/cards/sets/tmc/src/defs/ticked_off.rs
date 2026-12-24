use crate::helpers::*;
use crate::ids::TICKED_OFF;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ticked Off: Target creature gains double strike until end of turn. (It deals both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TICKED_OFF, "Ticked Off", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
    )
}
