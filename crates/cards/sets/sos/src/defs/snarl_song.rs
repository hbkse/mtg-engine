use crate::helpers::*;
use crate::ids::SNARL_SONG;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Snarl Song: Converge — Create two 0/0 green and blue Fractal creature tokens. Put X +1/+1 counters on each of them and you gain X life, where X is the number of colors of mana spent to cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SNARL_SONG, "Snarl Song", "{5}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("sos", token_ids::FRACTAL), 2).named("created"),
            Effect::PutCounters {
                on: Objects::named("created"),
                counter: CounterKind::PlusOnePlusOne,
                count: colors_spent(),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: colors_spent(),
            },
        ]),
    )
}
