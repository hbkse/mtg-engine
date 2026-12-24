use crate::helpers::*;
use crate::ids::OGRE_SAVANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Ogre Savant: When this creature enters, if {U} was spent to cast it, return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGRE_SAVANT,
        "Ogre Savant",
        "{4}{R}",
        &["Ogre", "Wizard"],
        3,
        2,
    )
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_enters(),
            spent(ManaType::Blue),
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, if {U} was spent to cast it, return target creature to its owner's hand."),
    )
}
