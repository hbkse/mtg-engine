use crate::helpers::*;
use crate::ids::SOLD_OUT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Sold Out: Exile target creature. If it was dealt damage this turn, create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOLD_OUT, "Sold Out", "{3}{B}").spell(
        vec![TargetSpec::creature()],
        // Whether it was dealt damage is read before it's exiled.
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature()
                    .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
            },
            Effect::seq(vec![Effect::exile(Objects::Target(0)), create_clue()]),
            Effect::exile(Objects::Target(0)),
        ),
    )
}
