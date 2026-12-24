use crate::ids::BURNING_HANDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Burning Hands: Burning Hands deals 2 damage to target creature or planeswalker. If that permanent is green, Burning Hands deals 6 damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BURNING_HANDS, "Burning Hands", "{1}{R}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::permanent().color(Color::Green),
            },
            Effect::damage(6, 0),
            Effect::damage(2, 0),
        ),
    )
}
