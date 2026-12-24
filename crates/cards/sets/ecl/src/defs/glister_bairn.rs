use crate::helpers::{creatures_you_control, vivid};
use crate::ids::GLISTER_BAIRN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Glister Bairn: Vivid — At the beginning of combat on your turn, another target creature you control gets +X/+X until end of turn, where X is the number of colors among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLISTER_BAIRN,
        "Glister Bairn",
        "{2}{G/U}{G/U}{G/U}",
        &["Ouphe"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::Pump {
                what: Objects::Target(0),
                power: vivid(),
                toughness: vivid(),
            },
        )
        .with_text("Vivid — At the beginning of combat on your turn, another target creature you control gets +X/+X until end of turn, where X is the number of colors among permanents you control."),
    )
}
