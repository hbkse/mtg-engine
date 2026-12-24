use crate::ids::BORROWED_MALEVOLENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Borrowed Malevolence: Escalate {2} (Pay this cost for each mode chosen beyond the first.)
// Choose one or both —
// • Target creature gets +1/+1 until end of turn.
// • Target creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BORROWED_MALEVOLENCE, "Borrowed Malevolence", "{B}")
        .modal_choose(
            2,
            false,
            vec![
                (vec![TargetSpec::creature()], Effect::pump(0, 1, 1)),
                (vec![TargetSpec::creature()], Effect::pump(0, -1, -1)),
            ],
        )
        .choosing_at_least(1)
        .escalate("{2}")
}
