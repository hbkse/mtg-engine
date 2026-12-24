use crate::ids::ELVISH_LOOKOUT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Elvish Lookout: Shroud (This creature can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELVISH_LOOKOUT, "Elvish Lookout", "{G}", &["Elf"], 1, 1)
        .with_keywords(&[Keyword::Shroud])
}
