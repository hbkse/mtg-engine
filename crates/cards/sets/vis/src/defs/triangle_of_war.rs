use crate::helpers::*;
use crate::ids::TRIANGLE_OF_WAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Triangle of War: {2}, Sacrifice this artifact: Target creature you control fights target creature an opponent controls. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TRIANGLE_OF_WAR, "Triangle of War", "{1}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::creature().opponent_controls(),
            ],
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        )
        .with_text("{2}, Sacrifice this artifact: Target creature you control fights target creature an opponent controls."),
    )
}
