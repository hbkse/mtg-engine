use crate::helpers::*;
use crate::ids::INSPIRING_CALL;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Inspiring Call: Draw a card for each creature you control with a +1/+1 counter on it. Those creatures gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INSPIRING_CALL, "Inspiring Call", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Aggregate {
                    over: Objects::Matching(
                        creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
                    ),
                    what: Aggregate::Count,
                },
            },
            Effect::gain_keyword(
                Objects::Matching(
                    creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
                ),
                Indestructible,
            ),
        ]),
    )
}
