use crate::helpers::*;
use crate::ids::EFFLORESCENCE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Efflorescence: Put two +1/+1 counters on target creature.
// Infusion — If you gained life this turn, that creature also gains trample and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EFFLORESCENCE, "Efflorescence", "{2}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
            Effect::when(
                gained_life_this_turn(),
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Trample),
                    Effect::gain_keyword(Objects::Target(0), Indestructible),
                ]),
            ),
        ]),
    )
}
