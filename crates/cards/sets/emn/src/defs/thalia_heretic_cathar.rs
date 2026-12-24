use crate::ids::THALIA_HERETIC_CATHAR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::target::ObjectFilter;

// Thalia, Heretic Cathar: First strike
// Creatures and nonbasic lands your opponents control enter tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THALIA_HERETIC_CATHAR,
        "Thalia, Heretic Cathar",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    // Rule 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersTapped {
        filter: ObjectFilter::creature().opponent_controls(),
    }))
    .with_ability(Ability::Static(StaticAbility::EntersTapped {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Land)
            .not_supertype(Supertype::Basic)
            .opponent_controls(),
    }))
}
