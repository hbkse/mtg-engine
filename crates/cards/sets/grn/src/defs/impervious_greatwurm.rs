use crate::ids::IMPERVIOUS_GREATWURM;
use mtg_engine_core::ability::Keyword::{Convoke, Indestructible};
use mtg_engine_core::card::CardDefinition;

// Impervious Greatwurm: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Indestructible
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPERVIOUS_GREATWURM,
        "Impervious Greatwurm",
        "{7}{G}{G}{G}",
        &["Wurm"],
        16,
        16,
    )
    .with_keywords(&[Convoke, Indestructible])
}
