use crate::ids::WOUND_REFLECTION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::turn::Step;

// Wound Reflection: At the beginning of each end step, each opponent loses life equal to the life they lost this turn. (Damage causes loss of life.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WOUND_REFLECTION, "Wound Reflection", "{5}{B}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::LoseLife {
                    player: PlayerRef::ThatPlayer,
                    amount: Amount::SumEvents {
                        event: EventFilter::new(EventKind::LifeLost)
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        window: Window::ThisTurn,
                    },
                }),
            },
        )
        .with_text("At the beginning of each end step, each opponent loses life equal to the life they lost this turn."),
    )
}
