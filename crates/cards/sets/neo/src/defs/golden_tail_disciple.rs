use crate::ids::GOLDEN_TAIL_DISCIPLE;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::{CardDefinition, CardType};

// Golden-Tail Disciple: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLDEN_TAIL_DISCIPLE,
        "Golden-Tail Disciple",
        "{2}{W}",
        &["Fox", "Monk"],
        2,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Lifelink])
}
