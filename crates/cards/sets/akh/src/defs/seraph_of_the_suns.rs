use crate::ids::SERAPH_OF_THE_SUNS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Seraph of the Suns: Flying
// Indestructible (Damage and effects that say "destroy" don't destroy this creature. If its toughness is 0 or less, it still dies.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERAPH_OF_THE_SUNS,
        "Seraph of the Suns",
        "{5}{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Indestructible])
}
