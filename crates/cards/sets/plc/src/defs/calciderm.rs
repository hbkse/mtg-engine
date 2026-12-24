use crate::ids::CALCIDERM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Calciderm: Shroud (This creature can't be the target of spells or abilities.)
// Vanishing 4 (This creature enters with four time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CALCIDERM, "Calciderm", "{2}{W}{W}", &["Beast"], 5, 5)
        .with_keywords(&[Keyword::Shroud])
        .vanishing(Some(4))
}
