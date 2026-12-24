use crate::ids::THORNSCAPE_FAMILIAR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Thornscape Familiar: Red spells and white spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORNSCAPE_FAMILIAR,
        "Thornscape Familiar",
        "{1}{G}",
        &["Insect"],
        2,
        1,
    )
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().color(Color::Red).color(Color::White),
        amount: 1,
        per: None,
    }))
}
