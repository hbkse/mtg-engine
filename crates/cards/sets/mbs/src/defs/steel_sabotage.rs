use crate::ids::STEEL_SABOTAGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Steel Sabotage: Choose one —
// • Counter target artifact spell.
// • Return target artifact to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STEEL_SABOTAGE, "Steel Sabotage", "{U}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::spell().with_type(CardType::Artifact),
            )],
            Effect::counter(0),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    ])
}
