use crate::ids::TAMIYO_MEETS_THE_STORY_CIRCLE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tamiyo Meets the Story Circle: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Until your next turn, whenever a creature attacks you or a planeswalker you control, it gets -2/-0 until end of turn.
// II — Discard any number of cards, then investigate twice for each card discarded this way.
// III — Shuffle up to three target cards from your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        TAMIYO_MEETS_THE_STORY_CIRCLE,
        "Tamiyo Meets the Story Circle",
        "{1}{U}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            // Rule 603.7b: a delayed trigger lasting until your next turn.
            Effect::delayed(
                DelayedAt::WheneverUntilYourNextTurn(Box::new(Trigger::attacks(
                    ObjectFilter::creature().attacking_you_or_your_planeswalker(),
                ))),
                Effect::pump(Objects::Triggering, -2, 0),
            ),
        )
        .with_text("I — Until your next turn, whenever a creature attacks you or a planeswalker you control, it gets -2/-0 until end of turn."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::seq(vec![
                Effect::DiscardAnyNumber {
                    player: PlayerRef::Controller,
                    max: None,
                }
                .named("discarded"),
                // One Clue at a time.
                Effect::Repeat {
                    times: Amount::Scaled(Box::new(Amount::named("discarded")), 2),
                    effect: Box::new(Effect::investigate()),
                },
            ]),
        )
        .with_text("II — Discard any number of cards, then investigate twice for each card discarded this way."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard().you_own())
                    .up_to(Amount::Fixed(3)),
            ],
            Effect::PutIntoLibrary {
                what: Objects::EachTarget,
                position: LibraryPosition::Shuffled,
            },
        )
        .with_text("III — Shuffle up to three target cards from your graveyard into your library."),
    )
}
