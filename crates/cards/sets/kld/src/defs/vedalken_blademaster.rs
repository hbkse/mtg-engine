use crate::ids::VEDALKEN_BLADEMASTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Vedalken Blademaster: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEDALKEN_BLADEMASTER,
        "Vedalken Blademaster",
        "{2}{U}",
        &["Vedalken", "Soldier"],
        2,
        3,
    )
    .with_ability(Ability::prowess())
}
