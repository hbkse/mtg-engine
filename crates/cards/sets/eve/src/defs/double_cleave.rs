use crate::ids::DOUBLE_CLEAVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Double Cleave: Target creature gains double strike until end of turn. (It deals both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DOUBLE_CLEAVE, "Double Cleave", "{1}{R/W}").spell(
        vec![TargetSpec::creature()],
        Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
    )
}
