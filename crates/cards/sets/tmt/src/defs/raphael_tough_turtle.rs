use crate::helpers::*;
use crate::ids::RAPHAEL_TOUGH_TURTLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Raphael, Tough Turtle: Alliance — Whenever another creature you control enters, Raphael deals 1 damage to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAPHAEL_TOUGH_TURTLE,
        "Raphael, Tough Turtle",
        "{1}{R}",
        &["Mutant", "Ninja", "Turtle"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![TargetSpec::opponent()],
            Effect::damage(1, 0),
        )
        .with_text("Alliance — Whenever another creature you control enters, Raphael deals 1 damage to target opponent."),
    )
}
