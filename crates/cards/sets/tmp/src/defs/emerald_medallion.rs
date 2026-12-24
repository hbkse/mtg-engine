use crate::ids::EMERALD_MEDALLION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Emerald Medallion: Green spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EMERALD_MEDALLION, "Emerald Medallion", "{2}").with_ability(
        Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().color(Color::Green),
            amount: 1,
            per: None,
        }),
    )
}
