use crate::helpers::*;
use crate::ids::TAMS_RESISTANCE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Tam's Resistance: Put a +1/+1 counter on up to one target creature. It gains vigilance until end of turn. Empower Jace 4. (Put four loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TAMS_RESISTANCE, "Tam's Resistance", "{1}{G/U}").spell(
        vec![TargetSpec::creature().optional()],
        Effect::seq(vec![
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
            Effect::gain_keyword(Objects::Target(0), Vigilance),
            Effect::empower_jace(4),
        ]),
    )
}
