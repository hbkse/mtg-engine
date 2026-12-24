use crate::ids::CROSISS_CHARM;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crosis's Charm: Choose one —
// • Return target permanent to its owner's hand.
// • Destroy target nonblack creature. It can't be regenerated.
// • Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CROSISS_CHARM, "Crosis's Charm", "{U}{B}{R}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
