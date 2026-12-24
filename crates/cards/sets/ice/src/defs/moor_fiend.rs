use crate::ids::MOOR_FIEND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Moor Fiend: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOOR_FIEND, "Moor Fiend", "{3}{B}", &["Horror"], 3, 3)
        .with_ability(Ability::landwalk_of_type("Swamp"))
}
