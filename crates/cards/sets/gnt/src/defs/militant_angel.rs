use crate::helpers::*;
use crate::ids::MILITANT_ANGEL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};

// Militant Angel: Flying, lifelink
// When this creature enters, create a number of 2/2 white Knight creature tokens with vigilance equal to the number of opponents you attacked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MILITANT_ANGEL,
        "Militant Angel",
        "{3}{W}{W}",
        &["Angel"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    // Rule 508.6: an opponent you attacked is one you declared a creature
    // attacking, not one whose planeswalker you attacked.
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("gnt", token_ids::KNIGHT_2_2_WHITE_VIGILANCE),
            Amount::CountPlayers {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::Happened {
                    event: EventFilter::new(EventKind::Attacked)
                        .by(Who::You)
                        .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::ThatPlayer)),
                    window: Window::ThisTurn,
                }),
            },
        ))
        .with_text("When this creature enters, create a number of 2/2 white Knight creature tokens with vigilance equal to the number of opponents you attacked this turn."),
    )
}
