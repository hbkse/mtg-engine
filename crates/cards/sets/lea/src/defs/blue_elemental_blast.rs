use crate::ids::BLUE_ELEMENTAL_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blue Elemental Blast: Choose one —
// • Counter target red spell.
// • Destroy target red permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLUE_ELEMENTAL_BLAST, "Blue Elemental Blast", "{U}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::spell().color(Color::Red))],
            Effect::counter(0),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().color(Color::Red),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
