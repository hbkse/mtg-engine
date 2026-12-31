use crate::helpers::*;
use crate::ids::SPLINTER_HAMATO_YOSHI;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Splinter, Hamato Yoshi: Sneak {B} (You may cast this spell for {B} if you also return an unblocked attacker you control to hand during the declare blockers step. He enters tapped and attacking.)
// Menace (This creature can't be blocked except by two or more creatures.)
// Other Ninjas you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPLINTER_HAMATO_YOSHI,
        "Splinter, Hamato Yoshi",
        "{1}{B}",
        &["Mutant", "Ninja", "Rat"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::sneak("{B}"))
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .you_control()
            .subtype("Ninja")
            .other(),
        1,
        1,
    ))
}
