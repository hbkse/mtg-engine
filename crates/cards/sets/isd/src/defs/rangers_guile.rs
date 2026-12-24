use crate::helpers::*;
use crate::ids::RANGERS_GUILE;
use mtg_engine_core::ability::Keyword::Hexproof;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Ranger's Guile: Target creature you control gets +1/+1 and gains hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(RANGERS_GUILE, "Ranger's Guile", "{G}").spell(
        vec![TargetSpec::creature().you_control()],
        pump_and_grant(0, 1, 1, Hexproof),
    )
}
