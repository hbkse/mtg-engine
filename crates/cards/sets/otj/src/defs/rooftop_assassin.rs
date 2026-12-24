use crate::helpers::*;
use crate::ids::ROOFTOP_ASSASSIN;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, TargetSpec};

// Rooftop Assassin: Flash
// Flying, lifelink
// When this creature enters, destroy target creature an opponent controls that was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROOFTOP_ASSASSIN,
        "Rooftop Assassin",
        "{3}{B}",
        &["Vampire", "Assassin"],
        2,
        2,
    )
    .with_keywords(&[Flash, Flying, Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                opponents_creature()
                    .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target creature an opponent controls that was dealt damage this turn."),
    )
}
