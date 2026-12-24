use crate::ids::LIVONYA_SILONE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::target::ObjectFilter;

// Livonya Silone: First strike; legendary landwalk
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIVONYA_SILONE,
        "Livonya Silone",
        "{2}{R}{R}{G}{G}",
        &["Human", "Warrior"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::landwalk(
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .supertype(Supertype::Legendary),
    ))
}
