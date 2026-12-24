use crate::ids::CLOUDS_LIMIT_BREAK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cloud's Limit Break: Tiered (Choose one additional cost.)
// • Cross-Slash — {0} — Destroy target tapped creature.
// • Blade Beam — {1} — Destroy any number of target tapped creatures with different controllers.
// • Omnislash — {3}{W} — Destroy all tapped creatures.
pub fn card() -> CardDefinition {
    let tapped = || ObjectFilter::creature().tapped(true);
    CardDefinition::instant(CLOUDS_LIMIT_BREAK, "Cloud's Limit Break", "{1}{W}").tiered(vec![
        (
            "{0}",
            vec![TargetSpec::object(tapped())],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            "{1}",
            vec![TargetSpec::object(tapped()).one_per_controller()],
            Effect::Destroy(Objects::EachTarget),
        ),
        (
            "{3}{W}",
            vec![],
            Effect::Destroy(Objects::Matching(tapped())),
        ),
    ])
}
