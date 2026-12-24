use crate::helpers::*;
use crate::ids::CASCADE_SEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Cascade Seer: When this creature enters, scry X, where X is the number of creatures in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CASCADE_SEER,
        "Cascade Seer",
        "{3}{U}",
        &["Merfolk", "Wizard"],
        3,
        3,
    )
    .with_ability(Ability::when_enters(Effect::scry(party_size())).with_text(
        "When this creature enters, scry X, where X is the number of creatures in your party.",
    ))
}
