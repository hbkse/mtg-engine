use crate::helpers::*;
use crate::ids::BITTER_DOWNFALL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Bitter Downfall: This spell costs {3} less to cast if it targets a creature that was dealt damage this turn.
// Destroy target creature. Its controller loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BITTER_DOWNFALL, "Bitter Downfall", "{3}{B}")
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature()
                    .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
            }),
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                lose(2, PlayerRef::ControllerOfTarget(0)),
            ]),
        )
}
