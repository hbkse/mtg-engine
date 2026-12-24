use crate::helpers::*;
use crate::ids::CRIMSON_OPERATIVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::PlayUntil;

// Crimson Operative: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// When this creature enters, exile the top card of your library. Until the end of your next turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRIMSON_OPERATIVE,
        "Crimson Operative",
        "{3}{R}",
        &["Human", "Villain"],
        3,
        2,
    )
    .also_type(Artifact)
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::when_enters(may_play_top(1, None, PlayUntil::EndOfYourNextTurn))
            .with_text("When this creature enters, exile the top card of your library. Until the end of your next turn, you may play that card."),
    )
}
