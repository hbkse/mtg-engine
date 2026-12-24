use crate::ids::VETERAN_DUNGEONEER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Veteran Dungeoneer: When this creature enters, venture into the dungeon. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VETERAN_DUNGEONEER,
        "Veteran Dungeoneer",
        "{3}{W}",
        &["Human", "Warrior"],
        3,
        4,
    )
    // Rule 701.49.
    .with_ability(
        Ability::when_enters(Effect::venture())
            .with_text("When this creature enters, venture into the dungeon."),
    )
}
