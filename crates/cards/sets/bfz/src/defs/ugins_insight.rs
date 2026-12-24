use crate::ids::UGINS_INSIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ugin's Insight: Scry X, where X is the greatest mana value among permanents you control, then draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UGINS_INSIGHT, "Ugin's Insight", "{3}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::scry(Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::permanent().you_control()),
                what: Aggregate::GreatestManaValue,
            }),
            Effect::draw(3),
        ]),
    )
}
