use crate::ids::THUNDER_THRASH_ELDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Thunder-Thrash Elder: Devour 3 (As this creature enters, you may sacrifice any number of creatures. It enters with three times that many +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDER_THRASH_ELDER,
        "Thunder-Thrash Elder",
        "{2}{R}",
        &["Lizard", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::devour(3))
}
