use crate::ids::HYDROBLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hydroblast: Choose one —
// • Counter target spell if it's red.
// • Destroy target permanent if it's red.
pub fn card() -> CardDefinition {
    // Any spell or permanent is a legal target; the colour is checked on
    // resolution (rule 608.2c).
    let if_red = |filter: ObjectFilter, effect: Effect| {
        Effect::when(
            Condition::Matches {
                what: Objects::Target(0),
                filter: filter.color(Color::Red),
            },
            effect,
        )
    };
    CardDefinition::instant(HYDROBLAST, "Hydroblast", "{U}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::spell())],
            if_red(ObjectFilter::spell(), Effect::counter(0)),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::permanent())],
            if_red(
                ObjectFilter::permanent(),
                Effect::Destroy(Objects::Target(0)),
            ),
        ),
    ])
}
