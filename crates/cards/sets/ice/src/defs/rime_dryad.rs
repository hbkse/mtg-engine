use crate::helpers::ice_age::snow;
use crate::ids::RIME_DRYAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Rime Dryad: Snow forestwalk (This creature can't be blocked as long as defending player controls a snow Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIME_DRYAD, "Rime Dryad", "{G}", &["Dryad"], 1, 2)
        .with_ability(Ability::landwalk(snow("Forest")))
}
