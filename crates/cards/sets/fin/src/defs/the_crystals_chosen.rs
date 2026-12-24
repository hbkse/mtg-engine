use crate::helpers::*;
use crate::ids::THE_CRYSTALS_CHOSEN;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// The Crystal's Chosen: Create four 1/1 colorless Hero creature tokens. Then put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THE_CRYSTALS_CHOSEN, "The Crystal's Chosen", "{5}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("fin", token_ids::HERO_1_1_COLORLESS), 4),
            put_counters(
                Objects::Matching(creatures_you_control()),
                CounterKind::PlusOnePlusOne,
                1,
            ),
        ]),
    )
}
