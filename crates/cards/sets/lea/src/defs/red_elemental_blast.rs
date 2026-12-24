use crate::ids::RED_ELEMENTAL_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Red Elemental Blast: Choose one —
// • Counter target blue spell.
// • Destroy target blue permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RED_ELEMENTAL_BLAST, "Red Elemental Blast", "{R}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::spell().color(Color::Blue))],
            Effect::counter(0),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().color(Color::Blue),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
