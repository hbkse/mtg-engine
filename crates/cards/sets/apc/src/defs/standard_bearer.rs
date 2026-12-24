use crate::helpers::*;
use crate::ids::STANDARD_BEARER;
use mtg_engine_core::card::CardDefinition;

// Standard Bearer: While an opponent is choosing targets as part of casting a spell they control or activating an ability they control, that player must choose at least one Flagbearer on the battlefield if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STANDARD_BEARER,
        "Standard Bearer",
        "{1}{W}",
        &["Human", "Flagbearer"],
        1,
        1,
    )
    .with_ability(opponents_must_target_a_flagbearer())
}
