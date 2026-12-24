use crate::ids::LIGHTNING_DART;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lightning Dart: Lightning Dart deals 1 damage to target creature. If that creature is white or blue, Lightning Dart deals 4 damage to it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIGHTNING_DART, "Lightning Dart", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().any_of(vec![
                    ObjectFilter::creature().color(Color::White),
                    ObjectFilter::creature().color(Color::Blue),
                ]),
            },
            Effect::damage(4, 0),
            Effect::damage(1, 0),
        ),
    )
}
