use crate::ids::UNSTOPPABLE_OGRE;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Unstoppable Ogre: When this creature enters, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNSTOPPABLE_OGRE,
        "Unstoppable Ogre",
        "{2}{R}",
        &["Ogre", "Warrior"],
        4,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("When this creature enters, target creature can't block this turn."),
    )
}
