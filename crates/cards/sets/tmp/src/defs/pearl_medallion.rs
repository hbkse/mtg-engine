use crate::ids::PEARL_MEDALLION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Pearl Medallion: White spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PEARL_MEDALLION, "Pearl Medallion", "{2}").with_ability(
        Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().color(Color::White),
            amount: 1,
            per: None,
        }),
    )
}
