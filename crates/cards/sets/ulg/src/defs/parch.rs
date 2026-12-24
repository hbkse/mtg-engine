use crate::ids::PARCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Parch: Choose one —
// • Parch deals 2 damage to any target.
// • Parch deals 4 damage to target blue creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PARCH, "Parch", "{1}{R}").modal(vec![
        (vec![TargetSpec::any_target()], Effect::damage(2, 0)),
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().color(Color::Blue),
            )],
            Effect::damage(4, 0),
        ),
    ])
}
