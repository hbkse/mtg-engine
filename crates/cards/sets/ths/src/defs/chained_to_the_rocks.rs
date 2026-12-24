use crate::helpers::*;
use crate::ids::CHAINED_TO_THE_ROCKS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chained to the Rocks: Enchant Mountain you control
// When this Aura enters, exile target creature an opponent controls until this Aura leaves the battlefield. (That creature returns under its owner's control.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CHAINED_TO_THE_ROCKS,
        "Chained to the Rocks",
        "{W}",
        ObjectFilter::permanent().subtype("Mountain").you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            // Rule 610.3: until this Aura leaves the battlefield.
            Effect::ExileUntilLeaves {
                what: Objects::Target(0),
                until: Objects::This,
            },
        )
        .with_text("When this Aura enters, exile target creature an opponent controls until this Aura leaves the battlefield. (That creature returns under its owner's control.)"),
    )
}
