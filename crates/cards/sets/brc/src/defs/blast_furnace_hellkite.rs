use crate::helpers::*;
use crate::ids::BLAST_FURNACE_HELLKITE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Blast-Furnace Hellkite: Artifact offering (You may cast this spell as though it had flash by sacrificing an artifact and paying the difference in mana costs between this and the sacrificed artifact. Mana cost includes color.)
// Flying, double strike
// Creatures attacking your opponents have double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLAST_FURNACE_HELLKITE,
        "Blast-Furnace Hellkite",
        "{7}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_ability(Ability::offering(
        ObjectFilter::permanent().with_type(CardType::Artifact),
    ))
    .with_keywords(&[Keyword::Flying, Keyword::DoubleStrike])
    .with_ability(Ability::grant(
        ObjectFilter::creature().attacking_player(ControllerFilter::Opponent),
        Keyword::DoubleStrike,
    ))
}
