use crate::ids::GUL_DUKAT_COLONIAL_PREFECT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};
use mtg_engine_core::turn::Step;

// Gul Dukat, Colonial Prefect: Menace
// At the beginning of each end step, each opponent loses life equal to the life that player lost this turn. You gain life equal to the life lost this way. (Damage causes loss of life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUL_DUKAT_COLONIAL_PREFECT,
        "Gul Dukat, Colonial Prefect",
        "{4}{B}{B}{B}",
        &["Cardassian", "Rogue"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::LoseLife {
                        player: PlayerRef::ThatPlayer,
                        amount: Amount::SumEvents {
                            event: EventFilter::life_lost(Who::Any)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisTurn,
                        },
                    }),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::SumEvents {
                        event: EventFilter::life_lost(Who::Opponent),
                        window: Window::ThisResolution,
                    },
                },
            ]),
        )
        .with_text("At the beginning of each end step, each opponent loses life equal to the life that player lost this turn. You gain life equal to the life lost this way."),
    )
}
