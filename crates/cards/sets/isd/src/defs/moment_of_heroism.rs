use crate::helpers::*;
use crate::ids::MOMENT_OF_HEROISM;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Moment of Heroism: Target creature gets +2/+2 and gains lifelink until end of turn. (Damage dealt by the creature also causes its controller to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOMENT_OF_HEROISM, "Moment of Heroism", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 2, 2, Lifelink),
    )
}
