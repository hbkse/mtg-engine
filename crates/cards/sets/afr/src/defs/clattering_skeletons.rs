use crate::ids::CLATTERING_SKELETONS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Clattering Skeletons: When this creature dies, venture into the dungeon. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLATTERING_SKELETONS,
        "Clattering Skeletons",
        "{3}{B}",
        &["Skeleton"],
        4,
        3,
    )
    .with_ability(
        Ability::when_dies(Effect::venture())
            .with_text("When this creature dies, venture into the dungeon."),
    )
}
