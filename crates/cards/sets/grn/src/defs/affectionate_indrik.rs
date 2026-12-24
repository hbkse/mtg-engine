use crate::helpers::*;
use crate::ids::AFFECTIONATE_INDRIK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Affectionate Indrik: When this creature enters, you may have it fight target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AFFECTIONATE_INDRIK,
        "Affectionate Indrik",
        "{5}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(opponents_creatures())],
        Effect::Optional {
            effect: Box::new(Effect::Fight {
                a: Objects::This,
                b: Objects::Target(0),
            }),
        },
    ).with_text("When this creature enters, you may have it fight target creature you don't control. (Each deals damage equal to its power to the other.)"))
}
