use crate::ids::KNOLLSPINE_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::TargetSpec;

// Knollspine Dragon: Flying
// When this creature enters, you may discard your hand and draw cards equal to the damage dealt to target opponent this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNOLLSPINE_DRAGON,
        "Knollspine Dragon",
        "{5}{R}{R}",
        &["Dragon"],
        7,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        // Rule 120.1: all damage dealt to that opponent
                        // this turn, from every source.
                        count: Amount::SumEvents {
                            event: EventFilter::new(EventKind::DamageDealt)
                                .with(EventPredicate::PlayerIs(PlayerRef::Target(0))),
                            window: Window::ThisTurn,
                        },
                    },
                ])),
            },
        )
        .with_text("When this creature enters, you may discard your hand and draw cards equal to the damage dealt to target opponent this turn."),
    )
}
