use crate::ids::GEYSER_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Geyser Drake: Flying
// During turns other than yours, spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GEYSER_DRAKE, "Geyser Drake", "{2}{U}", &["Drake"], 2, 3)
        .with_keywords(&[Flying])
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::YourTurn)),
            StaticAbility::CostReduction {
                spells: ObjectFilter::spell(),
                amount: 1,
                per: None,
            },
        ))
}
