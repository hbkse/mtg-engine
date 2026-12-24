use crate::helpers::*;
use crate::ids::NINTH_BRIDGE_PATROL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Ninth Bridge Patrol: Whenever another creature you control leaves the battlefield, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NINTH_BRIDGE_PATROL,
        "Ninth Bridge Patrol",
        "{1}{W}",
        &["Dwarf", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::leaves_battlefield(creatures_you_control().other()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever another creature you control leaves the battlefield, put a +1/+1 counter on this creature."),
    )
}
