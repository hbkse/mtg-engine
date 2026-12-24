use crate::ids::WEAPON_RACK;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Weapon Rack: This artifact enters with three +1/+1 counters on it.
// {T}: Move a +1/+1 counter from this artifact onto target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WEAPON_RACK, "Weapon Rack", "{4}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::MoveCounters {
                    from: Objects::This,
                    to: Objects::Target(0),
                    counter: Some(CounterKind::PlusOnePlusOne),
                    count: Some(Amount::Fixed(1)),
                },
            )
            .with_text("{T}: Move a +1/+1 counter from this artifact onto target creature. Activate only as a sorcery."),
        )
}
