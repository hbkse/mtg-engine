use crate::helpers::*;
use crate::ids::SUTURE_PRIEST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, That};

// Suture Priest: Whenever another creature you control enters, you may gain 1 life.
// Whenever a creature an opponent controls enters, you may have that player lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUTURE_PRIEST,
        "Suture Priest",
        "{1}{W}",
        &["Phyrexian", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("Whenever another creature you control enters, you may gain 1 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(opponents_creatures()),
            vec![],
            Effect::Optional {
                effect: Box::new(lose(1, PlayerRef::ControllerOf(That::Triggering))),
            },
        )
        .with_text("Whenever a creature an opponent controls enters, you may have that player lose 1 life."),
    )
}
