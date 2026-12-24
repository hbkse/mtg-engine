use crate::ids::DEADLY_INSECT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Deadly Insect: Shroud (This creature can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEADLY_INSECT, "Deadly Insect", "{4}{G}", &["Insect"], 6, 1)
        .with_keywords(&[Keyword::Shroud])
}
