use crate::ids::DEAD_REVELER;
use mtg_engine_core::card::CardDefinition;

// Dead Reveler: Unleash
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEAD_REVELER, "Dead Reveler", "{2}{B}", &["Zombie"], 2, 3).unleash()
}
