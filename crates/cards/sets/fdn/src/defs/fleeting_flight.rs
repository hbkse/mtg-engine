use crate::ids::FLEETING_FLIGHT;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Fleeting Flight: Put a +1/+1 counter on target creature. It gains flying until end of turn. Prevent all combat damage that would be dealt to it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLEETING_FLIGHT, "Fleeting Flight", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
            Effect::gain_keyword(Objects::Target(0), Flying),
            DamageShield::to(DamageTo::Target(0)).combat().effect(),
        ]),
    )
}
