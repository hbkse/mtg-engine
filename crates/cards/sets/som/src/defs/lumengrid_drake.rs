use crate::helpers::*;
use crate::ids::LUMENGRID_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lumengrid Drake: Flying
// Metalcraft — When this creature enters, if you control three or more artifacts, return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUMENGRID_DRAKE,
        "Lumengrid Drake",
        "{3}{U}",
        &["Drake"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            metalcraft(),
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Metalcraft — When this creature enters, if you control three or more artifacts, return target creature to its owner's hand."),
    )
}
