use crate::helpers::*;
use crate::ids::GIFT_OF_STRENGTH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Gift of Strength: Target creature gets +3/+3 and gains reach until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GIFT_OF_STRENGTH, "Gift of Strength", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 3, 3, Keyword::Reach),
    )
}
