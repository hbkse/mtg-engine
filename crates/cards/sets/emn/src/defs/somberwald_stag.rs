use crate::helpers::*;
use crate::ids::SOMBERWALD_STAG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Somberwald Stag: When this creature enters, you may have it fight target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOMBERWALD_STAG,
        "Somberwald Stag",
        "{3}{G}{G}",
        &["Elk"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Optional {
                effect: Box::new(Effect::Fight {
                    a: Objects::This,
                    b: Objects::Target(0),
                }),
            },
        )
        .with_text(
            "When this creature enters, you may have it fight target creature you don't control.",
        ),
    )
}
