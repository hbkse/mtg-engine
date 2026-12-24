use crate::ids::DEPUTIZED_PROTESTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Deputized Protester: Menace (This creature can't be blocked except by two or more creatures.)
// Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEPUTIZED_PROTESTER,
        "Deputized Protester",
        "{2}{R}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::melee())
}
