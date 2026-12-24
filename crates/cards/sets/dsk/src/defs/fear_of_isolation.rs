use crate::ids::FEAR_OF_ISOLATION;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Fear of Isolation: As an additional cost to cast this spell, return a permanent you control to its owner's hand.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEAR_OF_ISOLATION,
        "Fear of Isolation",
        "{1}{U}",
        &["Nightmare"],
        2,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::AdditionalCost(Cost::return_permanent(
        ObjectFilter::permanent().you_control(),
    )))
    .with_keywords(&[Flying])
}
