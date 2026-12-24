use crate::ids::SNAKESKIN_VEIL;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Snakeskin Veil: Put a +1/+1 counter on target creature you control. It gains hexproof until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SNAKESKIN_VEIL, "Snakeskin Veil", "{G}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
            Effect::gain_keyword(Objects::Target(0), Hexproof),
        ]),
    )
}
