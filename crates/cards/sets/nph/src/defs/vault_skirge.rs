use crate::ids::VAULT_SKIRGE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Vault Skirge: ({B/P} can be paid with either {B} or 2 life.)
// Flying
// Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAULT_SKIRGE,
        "Vault Skirge",
        "{1}{B/P}",
        &["Phyrexian", "Imp"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
}
