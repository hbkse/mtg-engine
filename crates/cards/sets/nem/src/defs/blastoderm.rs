use crate::ids::BLASTODERM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Blastoderm: Shroud (This creature can't be the target of spells or abilities.)
// Fading 3 (This creature enters with three fade counters on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLASTODERM, "Blastoderm", "{2}{G}{G}", &["Beast"], 5, 5)
        .with_keywords(&[Keyword::Shroud])
        .fading(3)
}
