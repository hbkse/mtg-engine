use crate::ids::SURGICAL_PRECISION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Surgical Precision: Choose one —
// • Destroy target creature with toughness 4 or greater. You gain 1 life.
// • You draw a card and gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SURGICAL_PRECISION, "Surgical Precision", "{1}{W}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().min_toughness(4),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::gain_life(1),
            ]),
        ),
        (
            vec![],
            Effect::seq(vec![Effect::draw(1), Effect::gain_life(2)]),
        ),
    ])
}
