use crate::helpers::*;
use crate::ids::FIRE_NATION_RAIDER;
use mtg_engine_core::card::CardDefinition;

// Fire Nation Raider: Raid — When this creature enters, if you attacked this turn, create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_NATION_RAIDER,
        "Fire Nation Raider",
        "{3}{R}",
        &["Human", "Soldier"],
        4,
        2,
    )
    .with_ability(raid_etb(create_clue()).with_text(
        "Raid — When this creature enters, if you attacked this turn, create a Clue token.",
    ))
}
