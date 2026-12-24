use crate::ids::FEAR_OF_EXPOSURE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Trample};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Fear of Exposure: As an additional cost to cast this spell, tap two untapped creatures and/or lands you control.
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEAR_OF_EXPOSURE,
        "Fear of Exposure",
        "{2}{G}",
        &["Nightmare"],
        5,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::AdditionalCost(Cost::tap_matching(
        ObjectFilter::permanent()
            .with(Predicate::Type(vec![CardType::Creature, CardType::Land]))
            .you_control()
            .tapped(false),
        2,
    )))
    .with_keywords(&[Trample])
}
