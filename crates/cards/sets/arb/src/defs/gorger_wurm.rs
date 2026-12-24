use crate::ids::GORGER_WURM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Gorger Wurm: Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with that many +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GORGER_WURM, "Gorger Wurm", "{3}{R}{G}", &["Wurm"], 5, 5)
        .with_ability(Ability::devour(1))
}
