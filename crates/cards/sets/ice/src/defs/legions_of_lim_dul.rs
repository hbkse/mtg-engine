use crate::helpers::ice_age::snow;
use crate::ids::LEGIONS_OF_LIM_DUL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Legions of Lim-Dûl: Snow swampwalk (This creature can't be blocked as long as defending player controls a snow Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEGIONS_OF_LIM_DUL,
        "Legions of Lim-Dûl",
        "{1}{B}{B}",
        &["Zombie"],
        2,
        3,
    )
    .with_ability(Ability::landwalk(snow("Swamp")))
}
