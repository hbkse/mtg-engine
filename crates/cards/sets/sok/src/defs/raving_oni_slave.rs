use crate::helpers::*;
use crate::ids::RAVING_ONI_SLAVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Raving Oni-Slave: When this creature enters or leaves the battlefield, you lose 3 life if you don't control a Demon.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAVING_ONI_SLAVE, "Raving Oni-Slave", "{1}{B}", &["Ogre", "Warrior"], 3, 3)
.with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_leaves()]), vec![], Effect::when(you_control_no("Demon"), lose(3, PlayerRef::Controller))).with_text("When this creature enters or leaves the battlefield, you lose 3 life if you don't control a Demon."))
}
