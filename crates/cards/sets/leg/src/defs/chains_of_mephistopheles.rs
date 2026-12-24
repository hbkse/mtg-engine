use crate::ids::CHAINS_OF_MEPHISTOPHELES;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Chains of Mephistopheles: If a player would draw a card except the first one they draw in each of their draw steps, that player discards a card instead. If the player discards a card this way, they draw a card. If the player doesn't discard a card this way, they mill a card.
pub fn card() -> CardDefinition {
    // "Except the first one they draw in each of their draw steps", for each player.
    let chain = |who: Who, their_turn: Condition| {
        let first = Condition::All(vec![
            their_turn,
            Condition::DuringStep(Step::Draw),
            Condition::Not(Box::new(Condition::Happened {
                event: EventFilter::drew(who),
                window: Window::ThisStep,
            })),
        ]);
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who,
                condition: Some(Condition::Not(Box::new(first))),
                already_drawn: 0,
            },
            instead: Instead::Effect(Box::new(Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::ThatPlayer,
                    count: Some(Amount::Fixed(1)),
                }
                .named("discarded"),
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::named("discarded"),
                        filter: ObjectFilter::in_zone(FilterZone::Any),
                    },
                    Effect::DrawCards {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Fixed(1),
                    },
                    Effect::Mill {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Fixed(1),
                    },
                ),
            ]))),
        })
    };
    CardDefinition::enchantment(
        CHAINS_OF_MEPHISTOPHELES,
        "Chains of Mephistopheles",
        "{1}{B}",
    )
    .with_ability(chain(Who::You, Condition::YourTurn))
    .with_ability(chain(
        Who::Opponent,
        Condition::Not(Box::new(Condition::YourTurn)),
    ))
}
