use crate::ids::COMMAND_TOWER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Command Tower: {T}: Add one mana of any color in your commander's color identity.
pub fn card() -> CardDefinition {
    // Rule 903.4f: without a commander it adds no mana (the ruling).
    CardDefinition::land(COMMAND_TOWER, "Command Tower").with_ability(Ability::mana_ability(
        vec![Cost::Tap],
        Effect::ProduceMana {
            mana: ManaProduce::CommanderColorIdentity,
            restriction: None,
            rider: None,
            persistent: false,
        },
    ))
}
