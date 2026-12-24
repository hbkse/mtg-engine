use crate::helpers::*;
use crate::ids::BORROWED_GRACE;
use mtg_engine_core::card::CardDefinition;

// Borrowed Grace: Escalate {1}{W} (Pay this cost for each mode chosen beyond the first.)
// Choose one or both —
// • Creatures you control get +2/+0 until end of turn.
// • Creatures you control get +0/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BORROWED_GRACE, "Borrowed Grace", "{2}{W}")
        .modal_choose(
            2,
            false,
            vec![(vec![], pump_team(2, 0)), (vec![], pump_team(0, 2))],
        )
        .choosing_at_least(1)
        .escalate("{1}{W}")
}
