use crate::helpers::*;
use crate::ids::RAVENOUS_COSMOZOAN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Ravenous Cosmozoan: This spell costs {1} less to cast for each noncreature, nonland card in your graveyard.
// Flying, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_COSMOZOAN,
        "Ravenous Cosmozoan",
        "{5}{R}",
        &["Fish"],
        3,
        3,
    )
    // Rule 118.7a.
    .with_ability(Ability::CostsLessBy(count(
        ObjectFilter::card_in_graveyard()
            .you_own()
            .not_type(CardType::Creature)
            .not_type(CardType::Land),
    )))
    .with_keywords(&[Flying, Haste])
}
