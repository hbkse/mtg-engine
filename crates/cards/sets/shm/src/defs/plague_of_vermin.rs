use crate::helpers::*;
use crate::ids::PLAGUE_OF_VERMIN;
use crate::token_ids::RAT_1_1_BLACK;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};

// Plague of Vermin: Starting with you, each player may pay any amount of life. Repeat this process until no one pays life. Each player creates a 1/1 black Rat creature token for each 1 life they paid this way.
pub fn card() -> CardDefinition {
    let paid = || EventFilter::life_lost(Who::Any).with(EventPredicate::LifePaid);
    CardDefinition::sorcery(PLAGUE_OF_VERMIN, "Plague of Vermin", "{6}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 608.2c: rounds, starting with you, while someone pays.
            Effect::RepeatWhile {
                effect: Box::new(Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayerStartingWithYou,
                    effect: Box::new(Effect::PayOrElse {
                        payer: PlayerRef::ThatPlayer,
                        cost: ResolutionCost::AnyAmountOfLife,
                        then: None,
                        otherwise: None,
                    }),
                }),
                condition: Condition::Happened {
                    event: paid(),
                    window: Window::ThisProcess,
                },
            },
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayerStartingWithYou,
                effect: Box::new(Effect::create_tokens_for(
                    PlayerRef::ThatPlayer,
                    token("shm", RAT_1_1_BLACK),
                    Amount::SumEvents {
                        event: paid().with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        window: Window::ThisResolution,
                    },
                )),
            },
        ]),
    )
}
