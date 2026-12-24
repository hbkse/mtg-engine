use crate::helpers::*;
use crate::ids::TEACHINGS_OF_THE_ARCHAICS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Teachings of the Archaics: If an opponent has more cards in hand than you, draw two cards. Draw three cards instead if an opponent has at least four more cards in hand than you.
pub fn card() -> CardDefinition {
    let more = |n: i32| Condition::ForAnyPlayer {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(count(
                    ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                )),
                Box::new(count(ObjectFilter::card_in_hand().you_own())),
            ),
            n,
        }),
    };
    CardDefinition::sorcery(
        TEACHINGS_OF_THE_ARCHAICS,
        "Teachings of the Archaics",
        "{2}{U}",
    )
    .with_subtypes(&["Lesson"])
    .spell(
        vec![],
        Effect::if_else(
            more(4),
            Effect::draw(3),
            Effect::when(more(1), Effect::draw(2)),
        ),
    )
}
