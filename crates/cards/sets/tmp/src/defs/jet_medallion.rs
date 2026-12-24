use crate::ids::JET_MEDALLION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Jet Medallion: Black spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JET_MEDALLION, "Jet Medallion", "{2}").with_ability(Ability::Static(
        StaticAbility::CostReduction {
            spells: ObjectFilter::spell().color(Color::Black),
            amount: 1,
            per: None,
        },
    ))
}
