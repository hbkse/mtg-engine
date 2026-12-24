use crate::ids::RUTHLESS_RADRAT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ruthless Radrat: Squad—Exile four cards from your graveyard. (As an additional cost to cast this spell, you may pay its squad cost any number of times. When this creature enters, create that many tokens that are copies of it.)
// Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUTHLESS_RADRAT,
        "Ruthless Radrat",
        "{1}{B}{B}",
        &["Rat", "Mutant"],
        2,
        2,
    )
    .squad_with(
        vec![Cost::exile_cards(
            ObjectFilter::card_in_graveyard().you_own(),
            4,
        )],
        "Exile four cards from your graveyard",
    )
    .with_keywords(&[Keyword::Menace])
}
