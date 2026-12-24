use crate::ids::BLUSTERSQUALL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blustersquall: Tap target creature you don't control.
// Overload {3}{U} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLUSTERSQUALL, "Blustersquall", "{U}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_overload(
            "{3}{U}",
            Effect::Tap(Objects::Matching(
                ObjectFilter::creature().opponent_controls(),
            )),
        )
}
