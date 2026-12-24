use crate::helpers::*;
use crate::ids::LEATHERHEAD_IRON_GATOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Leatherhead, Iron Gator: Trample, haste
// Whenever Leatherhead attacks, put two +1/+1 counters on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEATHERHEAD_IRON_GATOR,
        "Leatherhead, Iron Gator",
        "{5}{G}{G}",
        &["Crocodile", "Mutant", "Rogue"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::when_attacks(plus_one(Objects::Matching(creatures_you_control()), 2)).with_text(
            "Whenever Leatherhead attacks, put two +1/+1 counters on each creature you control.",
        ),
    )
}
