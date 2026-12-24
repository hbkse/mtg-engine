use crate::ids::FRENZIED_SADDLEBRUTE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Frenzied Saddlebrute: Haste
// All creatures can attack your opponents and planeswalkers your opponents control as though those creatures had haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRENZIED_SADDLEBRUTE,
        "Frenzied Saddlebrute",
        "{4}{R}",
        &["Orc", "Warrior"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::AttackAsThoughHaste {
        filter: ObjectFilter::creature(),
        defending: Some(Who::Opponent),
    }))
}
