use crate::ids::BLOODFIRE_EXPERT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Bloodfire Expert: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODFIRE_EXPERT,
        "Bloodfire Expert",
        "{2}{R}",
        &["Efreet", "Monk"],
        3,
        1,
    )
    .with_ability(Ability::prowess())
}
