use crate::ids::PALE_BEARS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Pale Bears: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PALE_BEARS, "Pale Bears", "{2}{G}", &["Bear"], 2, 2)
        .with_ability(Ability::landwalk_of_type("Island"))
}
