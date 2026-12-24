use crate::ids::LUCENT_LIMINID;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Lucent Liminid: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUCENT_LIMINID,
        "Lucent Liminid",
        "{3}{W}{W}",
        &["Elemental"],
        3,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Flying])
}
