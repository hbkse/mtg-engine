use crate::helpers::*;
use crate::ids::PYROPHOBIA;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pyrophobia: Pyrophobia deals 3 damage to target creature. Cowards can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PYROPHOBIA, "Pyrophobia", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(3, 0),
            // Rule 611.2c: it covers later Cowards too.
            Effect::restrict(
                Objects::Matching(ObjectFilter::creature().subtype("Coward")),
                Restriction::CantBlock,
            ),
        ]),
    )
}
