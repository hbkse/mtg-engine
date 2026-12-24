use crate::ids::ENRAGED_REVOLUTIONARY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Enraged Revolutionary: Dethrone (Whenever this creature attacks the player with the most life or tied for most life, put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENRAGED_REVOLUTIONARY,
        "Enraged Revolutionary",
        "{2}{R}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_ability(Ability::dethrone())
}
