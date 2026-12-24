use crate::helpers::*;
use crate::ids::COALITION_HONOR_GUARD;
use mtg_engine_core::card::CardDefinition;

// Coalition Honor Guard: While an opponent is choosing targets as part of casting a spell they control or activating an ability they control, that player must choose at least one Flagbearer on the battlefield if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COALITION_HONOR_GUARD,
        "Coalition Honor Guard",
        "{3}{W}",
        &["Human", "Flagbearer"],
        2,
        4,
    )
    .with_ability(opponents_must_target_a_flagbearer())
}
