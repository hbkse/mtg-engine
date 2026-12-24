use crate::ids::SAPPHIRE_MEDALLION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sapphire Medallion: Blue spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SAPPHIRE_MEDALLION, "Sapphire Medallion", "{2}").with_ability(
        Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().color(Color::Blue),
            amount: 1,
            per: None,
        }),
    )
}
