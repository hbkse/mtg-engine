use crate::ids::ACTIVE_VOLCANO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Active Volcano: Choose one —
// • Destroy target blue permanent.
// • Return target Island to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ACTIVE_VOLCANO, "Active Volcano", "{R}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().color(Color::Blue),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Island"),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    ])
}
