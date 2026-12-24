use crate::ids::ESSENCE_INFUSION;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Essence Infusion: Put two +1/+1 counters on target creature. It gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ESSENCE_INFUSION, "Essence Infusion", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
            Effect::gain_keyword(Objects::Target(0), Lifelink),
        ]),
    )
}
