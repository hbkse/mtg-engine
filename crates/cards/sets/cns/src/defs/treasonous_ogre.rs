use crate::helpers::*;
use crate::ids::TREASONOUS_OGRE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Treasonous Ogre: Dethrone (Whenever this creature attacks the player with the most life or tied for most life, put a +1/+1 counter on it.)
// Pay 3 life: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREASONOUS_OGRE,
        "Treasonous Ogre",
        "{3}{R}",
        &["Ogre", "Shaman"],
        2,
        3,
    )
    .with_ability(Ability::dethrone())
    .with_ability(mana_ability(
        vec![Cost::PayLife(3)],
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Red])),
    ))
}
