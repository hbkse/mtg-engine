use crate::helpers::*;
use crate::ids::DEVOURING_HELLION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Devouring Hellion: As this creature enters, you may sacrifice any number of creatures and/or planeswalkers. If you do, it enters with twice that many +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVOURING_HELLION,
        "Devouring Hellion",
        "{2}{R}",
        &["Hellion"],
        2,
        2,
    )
    .with_ability(Ability::devour_quality(creature_or_planeswalker(), 2))
}
