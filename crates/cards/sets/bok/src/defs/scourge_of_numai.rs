use crate::helpers::*;
use crate::ids::SCOURGE_OF_NUMAI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Scourge of Numai: At the beginning of your upkeep, you lose 2 life if you don't control an Ogre.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCOURGE_OF_NUMAI,
        "Scourge of Numai",
        "{3}{B}",
        &["Demon", "Spirit"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::when(you_control_no("Ogre"), lose(2, PlayerRef::Controller)),
        )
        .with_text(
            "At the beginning of your upkeep, you lose 2 life if you don't control an Ogre.",
        ),
    )
}
