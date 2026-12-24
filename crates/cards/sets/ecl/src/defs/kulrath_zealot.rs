use crate::helpers::*;
use crate::ids::KULRATH_ZEALOT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Kulrath Zealot: When this creature enters, exile the top card of your library. Until the end of your next turn, you may play that card.
// Basic landcycling {1}{R} ({1}{R}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KULRATH_ZEALOT,
        "Kulrath Zealot",
        "{5}{R}",
        &["Elemental", "Warrior"],
        6,
        5,
    )
    .with_ability(
        Ability::when_enters(may_play_top(1, None, PlayUntil::EndOfYourNextTurn)).with_text(
            "When this creature enters, exile the top card of your library. Until the end of your next turn, you may play that card.",
        ),
    )
    .with_ability(Ability::typecycling("Basic land", "{1}{R}"))
}
