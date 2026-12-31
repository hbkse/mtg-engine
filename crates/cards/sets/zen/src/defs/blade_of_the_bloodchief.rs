use crate::helpers::*;
use crate::ids::BLADE_OF_THE_BLOODCHIEF;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Blade of the Bloodchief: Whenever a creature dies, put a +1/+1 counter on equipped creature. If equipped creature is a Vampire, put two +1/+1 counters on it instead.
// Equip {1}
pub fn card() -> CardDefinition {
    let equipped = || Objects::Matching(ObjectFilter::attached());
    CardDefinition::equipment(BLADE_OF_THE_BLOODCHIEF, "Blade of the Bloodchief", "{1}", "{1}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature()),
                vec![],
                Effect::if_else(
                    Condition::Matches {
                        what: equipped(),
                        filter: ObjectFilter::permanent().subtype("Vampire"),
                    },
                    put_counters(equipped(), CounterKind::PlusOnePlusOne, 2),
                    put_counters(equipped(), CounterKind::PlusOnePlusOne, 1),
                ),
            )
            .with_text("Whenever a creature dies, put a +1/+1 counter on equipped creature. If equipped creature is a Vampire, put two +1/+1 counters on it instead."),
        )
}
