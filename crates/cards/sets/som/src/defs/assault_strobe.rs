use crate::ids::ASSAULT_STROBE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Assault Strobe: Target creature gains double strike until end of turn. (It deals both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ASSAULT_STROBE, "Assault Strobe", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
    )
}
