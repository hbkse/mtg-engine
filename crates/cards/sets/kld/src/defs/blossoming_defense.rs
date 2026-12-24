use crate::helpers::*;
use crate::ids::BLOSSOMING_DEFENSE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Blossoming Defense: Target creature you control gets +2/+2 and gains hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLOSSOMING_DEFENSE, "Blossoming Defense", "{G}").spell(
        vec![TargetSpec::creature().you_control()],
        pump_and_grant(0, 2, 2, Keyword::Hexproof),
    )
}
