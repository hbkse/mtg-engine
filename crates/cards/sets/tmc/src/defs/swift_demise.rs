use crate::helpers::*;
use crate::ids::SWIFT_DEMISE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, TargetSpec};

// Swift Demise: Swift Demise deals 1 damage to target creature. Then destroy each creature you don't control that was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SWIFT_DEMISE, "Swift Demise", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(1, 0),
            Effect::Destroy(Objects::Matching(opponents_creature().events_this_turn(
                EventFilter::new(EventKind::DamageDealt),
                EventRole::Object,
            ))),
        ]),
    )
}
