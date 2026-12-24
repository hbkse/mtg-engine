use crate::ids::DARKSTEEL_GARGOYLE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

// Darksteel Gargoyle: Flying
// Indestructible (Damage and effects that say "destroy" don't destroy this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARKSTEEL_GARGOYLE,
        "Darksteel Gargoyle",
        "{7}",
        &["Gargoyle"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying, Keyword::Indestructible])
}
