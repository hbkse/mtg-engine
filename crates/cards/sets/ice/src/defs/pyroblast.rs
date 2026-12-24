use crate::ids::PYROBLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pyroblast: Choose one —
// • Counter target spell if it's blue.
// • Destroy target permanent if it's blue.
pub fn card() -> CardDefinition {
    // Any spell or permanent is a legal target; the colour is checked on
    // resolution (rule 608.2c).
    let if_blue = |filter: ObjectFilter, effect: Effect| {
        Effect::when(
            Condition::Matches {
                what: Objects::Target(0),
                filter: filter.color(Color::Blue),
            },
            effect,
        )
    };
    CardDefinition::instant(PYROBLAST, "Pyroblast", "{R}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::spell())],
            if_blue(ObjectFilter::spell(), Effect::counter(0)),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::permanent())],
            if_blue(
                ObjectFilter::permanent(),
                Effect::Destroy(Objects::Target(0)),
            ),
        ),
    ])
}
