use crate::helpers::*;
use crate::ids::IVY_LANE_DENIZEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Ivy Lane Denizen: Whenever another green creature you control enters, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IVY_LANE_DENIZEN,
        "Ivy Lane Denizen",
        "{3}{G}",
        &["Elf", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().color(Color::Green).other()),
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("Whenever another green creature you control enters, put a +1/+1 counter on target creature."),
    )
}
