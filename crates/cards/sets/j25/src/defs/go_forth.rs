use crate::helpers::*;
use crate::ids::GO_FORTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::TargetSpec;

// Go Forth: Choose one —
// • Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// • Target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GO_FORTH, "Go Forth", "{G}").modal(vec![
        (vec![], search_basic_lands(1, CardDestination::Hand)),
        (vec![TargetSpec::creature()], Effect::pump(0, 2, 2)),
    ])
}
