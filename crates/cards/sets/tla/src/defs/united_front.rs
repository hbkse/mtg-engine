use crate::helpers::{creatures_you_control, token};
use crate::ids::UNITED_FRONT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// United Front: Create X 1/1 white Ally creature tokens, then put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNITED_FRONT, "United Front", "{X}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("tla", token_ids::ALLY)),
                count: Amount::X,
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
            Effect::PutCounters {
                on: Objects::Matching(creatures_you_control()),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ]),
    )
}
