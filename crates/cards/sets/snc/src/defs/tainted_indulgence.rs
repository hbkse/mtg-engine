use crate::helpers::*;
use crate::ids::TAINTED_INDULGENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tainted Indulgence: Draw two cards. Then discard a card unless there are five or more mana values among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TAINTED_INDULGENCE, "Tainted Indulgence", "{U}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            Effect::when(
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                        what: Aggregate::DistinctManaValues,
                    },
                    n: 5,
                })),
                discard(1),
            ),
        ]),
    )
}
