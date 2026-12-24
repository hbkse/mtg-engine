use crate::helpers::*;
use crate::ids::ANGELIC_BLESSING;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Angelic Blessing: Target creature gets +3/+3 and gains flying until end of turn. (It can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANGELIC_BLESSING, "Angelic Blessing", "{2}{W}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 3, 3, Flying),
    )
}
