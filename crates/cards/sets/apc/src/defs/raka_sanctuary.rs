use crate::helpers::*;
use crate::ids::RAKA_SANCTUARY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Raka Sanctuary: At the beginning of your upkeep, if you control a white or blue permanent, this enchantment deals 1 damage to target creature. If you control a white permanent and a blue permanent, this enchantment deals 3 damage instead.
pub fn card() -> CardDefinition {
    let white = || you_control_one(ObjectFilter::permanent().color(Color::White));
    let blue = || you_control_one(ObjectFilter::permanent().color(Color::Blue));
    CardDefinition::enchantment(RAKA_SANCTUARY, "Raka Sanctuary", "{2}{R}").with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::Any(vec![white(), blue()]),
            vec![TargetSpec::creature()],
            Effect::if_else(
                Condition::All(vec![white(), blue()]),
                Effect::damage(3, 0),
                Effect::damage(1, 0),
            ),
        )
        .with_text("At the beginning of your upkeep, if you control a white or blue permanent, this enchantment deals 1 damage to target creature. If you control a white permanent and a blue permanent, this enchantment deals 3 damage instead."),
    )
}
