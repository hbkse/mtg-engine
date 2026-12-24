use crate::helpers::*;
use crate::ids::GNARLED_EFFIGY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Gnarled Effigy: {4}, {T}: Put a -1/-1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GNARLED_EFFIGY, "Gnarled Effigy", "{4}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{4}, {T}: Put a -1/-1 counter on target creature."),
    )
}
