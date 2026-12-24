use crate::ids::SKY_BLESSED_SAMURAI;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Sky-Blessed Samurai: Affinity for enchantments (This spell costs {1} less to cast for each enchantment you control.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKY_BLESSED_SAMURAI,
        "Sky-Blessed Samurai",
        "{6}{W}",
        &["Human", "Samurai"],
        4,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::Affinity(
        ObjectFilter::permanent()
            .with_type(CardType::Enchantment)
            .you_control(),
    ))
    .with_keywords(&[Keyword::Flying])
}
