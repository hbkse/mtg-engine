use crate::helpers::*;
use crate::ids::THE_DECK_OF_MANY_THINGS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef, That};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// The Deck of Many Things: {2}, {T}: Roll a d20 and subtract the number of cards in your hand. If the result is 0 or less, discard your hand.
// 1—9 | Return a card at random from your graveyard to your hand.
// 10—19 | Draw two cards.
// 20 | Put a creature card from any graveyard onto the battlefield under your control. When that creature dies, its owner loses the game.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_DECK_OF_MANY_THINGS, "The Deck of Many Things", "{5}")
        .legendary()
        // Rules 706.2 / 706.3a.
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::roll_die(
                    20,
                    vec![
                        (
                            1,
                            9,
                            Effect::seq(vec![
                                Effect::ChooseAtRandom {
                                    among: Objects::Matching(
                                        ObjectFilter::card_in_graveyard().you_own(),
                                    ),
                                    filter: ObjectFilter::card_in_graveyard().you_own(),
                                    count: 1,
                                }.named("chosen"),
                                Effect::ReturnToHand(Objects::named("chosen")),
                            ]),
                        ),
                        (10, 19, Effect::draw(2)),
                        (
                            20,
                            20,
                            Effect::seq(vec![
                                Effect::choose_objects(
                                    PlayerRef::Controller,
                                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                                    1,
                                ).named("chosen"),
                                Effect::PutOntoBattlefield {
                                    what: Objects::named("chosen"),
                                    owner_controls: false,
                                    under: Some(PlayerRef::Controller),
                                    attached_to: None,
                                    tapped: false,
                                    counters: vec![],
                                }.named("entered"),
                                // Rule 603.7c: the delayed trigger follows
                                // the creature put onto the battlefield.
                                Effect::delayed(
                                    DelayedAt::LeavesBattlefield {
                                        target: Objects::named("entered"),
                                        to_graveyard: true,
                                        to_exile: false,
                                        elsewhere: false,
                                    },
                                    Effect::LoseGame {
                                        player: PlayerRef::OwnerOf(That::Triggering),
                                    },
                                ),
                            ]),
                        ),
                    ],
                )
                .die_modifier(Amount::Scaled(
                    Box::new(Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                        what: Aggregate::Count,
                    }),
                    -1,
                ))
                .die_result_at_most(
                    0,
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                ),
            )
            .with_text("{2}, {T}: Roll a d20 and subtract the number of cards in your hand. If the result is 0 or less, discard your hand."),
        )
}
