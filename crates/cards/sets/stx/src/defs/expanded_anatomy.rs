use crate::ids::EXPANDED_ANATOMY;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Expanded Anatomy: Put two +1/+1 counters on target creature. It gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPANDED_ANATOMY, "Expanded Anatomy", "{3}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(2),
                },
                Effect::gain_keyword(Objects::Target(0), Vigilance),
            ]),
        )
}
