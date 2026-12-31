use crate::helpers::*;
use crate::ids::ROBBER_OF_THE_RICH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Robber of the Rich: Reach, haste
// Whenever this creature attacks, if defending player has more cards in hand than you, exile the top card of their library. During any turn you attacked with a Rogue, you may cast that card and you may spend mana as though it were mana of any color to cast that spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROBBER_OF_THE_RICH,
        "Robber of the Rich",
        "{1}{R}",
        &["Human", "Archer", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Haste])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(count(
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::DefendingPlayer),
                    )),
                    Box::new(count(ObjectFilter::card_in_hand().you_own())),
                ),
                n: 1,
            },
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::DefendingPlayer,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms {
                        any_color: true,
                        // Rule 601.3: only during a turn you attacked with a Rogue.
                        condition: Some(Condition::Happened {
                            event: EventFilter::new(EventKind::Attacked)
                                .object(ObjectFilter::permanent().you_control().subtype("Rogue")),
                            window: Window::ThisTurn,
                        }),
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("Whenever this creature attacks, if defending player has more cards in hand than you, exile the top card of their library. During any turn you attacked with a Rogue, you may cast that card and you may spend mana as though it were mana of any color to cast that spell."),
    )
}
