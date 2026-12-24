use crate::helpers::*;
use crate::ids::RAPHAEL_THE_NIGHTWATCHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Raphael, the Nightwatcher: Sneak {1}{R}{R} (You may cast this spell for {1}{R}{R} if you also return an unblocked attacker you control to hand during the declare blockers step. He enters tapped and attacking.)
// Attacking creatures you control have double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAPHAEL_THE_NIGHTWATCHER,
        "Raphael, the Nightwatcher",
        "{2}{R}{R}",
        &["Mutant", "Ninja", "Turtle"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::sneak("{1}{R}{R}"))
    .with_ability(Ability::grant(
        creatures_you_control().attacking(),
        Keyword::DoubleStrike,
    ))
}
