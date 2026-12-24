use crate::helpers::*;
use crate::ids::EDGAR_KING_OF_FIGARO;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Edgar, King of Figaro: When Edgar enters, draw a card for each artifact you control.
// Two-Headed Coin — The first time you flip one or more coins each turn, those coins come up heads and you win those flips.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EDGAR_KING_OF_FIGARO,
        "Edgar, King of Figaro",
        "{4}{U}{U}",
        &["Human", "Artificer", "Noble"],
        4,
        5,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
        })
        .with_text("When Edgar enters, draw a card for each artifact you control."),
    )
    // Rule 705.3: while you haven't flipped coins this turn.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::Happened {
            event: EventFilter::flipped_coins(Who::You),
            window: Window::ThisTurn,
        })),
        StaticAbility::CoinsComeUpHeads { who: Who::You },
    ))
}
