use crate::helpers::*;
use crate::ids::SPECTACLE_MAGE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Spectacle Mage: Flying
// Instant and sorcery spells you cast with mana value 5 or greater cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECTACLE_MAGE,
        "Spectacle Mage",
        "{1}{U}{R}",
        &["Bird", "Shaman"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: instant_or_sorcery_spell().min_mana_value(5),
        amount: 1,
        per: None,
    }))
}
