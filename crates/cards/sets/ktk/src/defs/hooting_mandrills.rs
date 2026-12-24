use crate::ids::HOOTING_MANDRILLS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Hooting Mandrills: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOOTING_MANDRILLS,
        "Hooting Mandrills",
        "{5}{G}",
        &["Ape"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Delve, Keyword::Trample])
}
