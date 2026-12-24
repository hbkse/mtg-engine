use crate::helpers::*;
use crate::ids::KOZILEKS_PATHFINDER;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kozilek's Pathfinder: {C}: Target creature can't block this creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOZILEKS_PATHFINDER,
        "Kozilek's Pathfinder",
        "{6}",
        &["Eldrazi"],
        5,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{C}")],
            vec![TargetSpec::creature()],
            Effect::restrict(
                Objects::Target(0),
                Restriction::CantBlockCreatures(ObjectFilter::attached_self()),
            ),
        )
        .with_text("{C}: Target creature can't block this creature this turn."),
    )
}
