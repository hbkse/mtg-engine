use crate::helpers::*;
use crate::ids::ARON_BENALIAS_RUIN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Aron, Benalia's Ruin: Menace (This creature can't be blocked except by two or more creatures.)
// {W}{B}, {T}, Sacrifice another creature: Put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARON_BENALIAS_RUIN,
        "Aron, Benalia's Ruin",
        "{W}{W}{B}",
        &["Phyrexian", "Human"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::activated(
            vec![
                mana("{W}{B}"),
                Cost::Tap,
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            plus_one_counter_on(Objects::Matching(creatures_you_control())),
        )
        .with_text("{W}{B}, {T}, Sacrifice another creature: Put a +1/+1 counter on each creature you control."),
    )
}
