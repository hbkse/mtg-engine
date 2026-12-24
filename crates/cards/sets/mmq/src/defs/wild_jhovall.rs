use crate::ids::WILD_JHOVALL;
use mtg_engine_core::card::CardDefinition;

// Wild Jhovall: (no text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILD_JHOVALL, "Wild Jhovall", "{3}{R}", &["Cat"], 3, 3)
}
