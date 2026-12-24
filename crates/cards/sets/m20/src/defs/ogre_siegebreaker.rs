use crate::helpers::*;
use crate::ids::OGRE_SIEGEBREAKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Ogre Siegebreaker: {2}{B}{R}: Destroy target creature that was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGRE_SIEGEBREAKER,
        "Ogre Siegebreaker",
        "{2}{B}{R}",
        &["Ogre", "Berserker"],
        4,
        3,
    )
    .with_ability(
        // Rule 120.1: it was what the damage was dealt to.
        Ability::activated(
            vec![mana("{2}{B}{R}")],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{2}{B}{R}: Destroy target creature that was dealt damage this turn."),
    )
}
