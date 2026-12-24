use crate::ids::DWARVEN_GRUNT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Dwarven Grunt: Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DWARVEN_GRUNT, "Dwarven Grunt", "{R}", &["Dwarf"], 1, 1)
        .with_keywords(&[Keyword::Mountainwalk])
}
