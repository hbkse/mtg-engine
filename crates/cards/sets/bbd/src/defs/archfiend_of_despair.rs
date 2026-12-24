use crate::ids::ARCHFIEND_OF_DESPAIR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};
use mtg_engine_core::turn::Step;

// Archfiend of Despair: Flying
// Your opponents can't gain life.
// At the beginning of each end step, each opponent loses life equal to the life that player lost this turn. (Damage causes loss of life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHFIEND_OF_DESPAIR,
        "Archfiend of Despair",
        "{6}{B}{B}",
        &["Demon"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::cant_gain_life(
        Who::Opponent,
    )))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::LoseLife {
                    player: PlayerRef::ThatPlayer,
                    // As it resolves: the loss from another such ability
                    // counts.
                    amount: Amount::SumEvents {
                        event: EventFilter::life_lost(Who::Any)
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        window: Window::ThisTurn,
                    },
                }),
            },
        )
        .with_text("At the beginning of each end step, each opponent loses life equal to the life that player lost this turn."),
    )
}
