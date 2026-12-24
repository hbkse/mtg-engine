use crate::helpers::*;
use crate::ids::RIDING_RED_HARE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Riding Red Hare: Target creature gets +3/+3 and gains horsemanship until end of turn. (It can't be blocked except by creatures with horsemanship.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RIDING_RED_HARE, "Riding Red Hare", "{2}{W}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 3, 3, Keyword::Horsemanship),
    )
}
