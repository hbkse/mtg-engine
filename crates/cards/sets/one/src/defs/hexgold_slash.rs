use crate::ids::HEXGOLD_SLASH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hexgold Slash: Hexgold Slash deals 2 damage to target creature. If that creature has toxic, Hexgold Slash deals 4 damage to that creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEXGOLD_SLASH, "Hexgold Slash", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::permanent().with_toxic(),
            },
            Effect::damage(4, 0),
            Effect::damage(2, 0),
        ),
    )
}
