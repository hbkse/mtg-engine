use crate::ids::HEAD_OF_SECURITY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Head of Security: First strike (This creature deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEAD_OF_SECURITY,
        "Head of Security",
        "{1}{W}",
        &["Andorian", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
}
