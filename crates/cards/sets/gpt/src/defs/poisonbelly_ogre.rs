use crate::helpers::*;
use crate::ids::POISONBELLY_OGRE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Poisonbelly Ogre: Whenever another creature enters, its controller loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POISONBELLY_OGRE,
        "Poisonbelly Ogre",
        "{4}{B}",
        &["Ogre", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().other()),
            vec![],
            lose(1, PlayerRef::ControllerOf(That::Triggering)),
        )
        .with_text("Whenever another creature enters, its controller loses 1 life."),
    )
}
