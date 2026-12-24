use crate::helpers::*;
use crate::ids::BLOOD_SEEKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Blood Seeker: Whenever a creature an opponent controls enters, you may have that player lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_SEEKER,
        "Blood Seeker",
        "{1}{B}",
        &["Vampire", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().opponent_controls()),
            vec![],
            Effect::Optional {
                effect: Box::new(lose(1, PlayerRef::ControllerOf(That::Triggering))),
            },
        )
        .with_text("Whenever a creature an opponent controls enters, you may have that player lose 1 life."),
    )
}
