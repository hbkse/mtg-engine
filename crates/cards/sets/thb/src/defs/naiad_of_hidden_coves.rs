use crate::ids::NAIAD_OF_HIDDEN_COVES;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Naiad of Hidden Coves: During turns other than yours, spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAIAD_OF_HIDDEN_COVES,
        "Naiad of Hidden Coves",
        "{2}{U}",
        &["Nymph"],
        2,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::YourTurn)),
        StaticAbility::CostReduction {
            spells: ObjectFilter::spell().you_control(),
            amount: 1,
            per: None,
        },
    ))
}
