use crate::ids::BANES_CONTINGENCY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bane's Contingency: Counter target spell. If that spell targets a commander you control, instead counter that spell, scry 2, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BANES_CONTINGENCY, "Bane's Contingency", "{1}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::spell()
                    .targeting(ObjectFilter::permanent().commander().you_control()),
            },
            Effect::seq(vec![Effect::counter(0), Effect::scry(2), Effect::draw(1)]),
            Effect::counter(0),
        ),
    )
}
