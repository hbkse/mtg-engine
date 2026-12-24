use crate::ids::UNSPARING_BOLTCASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Unsparing Boltcaster: When this creature enters, it deals 5 damage to target creature an opponent controls that was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNSPARING_BOLTCASTER,
        "Unsparing Boltcaster",
        "{2}{R}",
        &["Ogre", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                // Rule 700.1: "was dealt damage this turn" is a damage event
                // with the creature as its object.
                ObjectFilter::creature()
                    .opponent_controls()
                    .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
            )],
            Effect::damage(5, 0),
        )
        .with_text("When this creature enters, it deals 5 damage to target creature an opponent controls that was dealt damage this turn."),
    )
}
