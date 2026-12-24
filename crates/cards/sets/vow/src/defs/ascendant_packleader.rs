use crate::helpers::*;
use crate::ids::ASCENDANT_PACKLEADER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Ascendant Packleader: This creature enters with a +1/+1 counter on it if you control a permanent with mana value 4 or greater.
// Whenever you cast a spell with mana value 4 or greater, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ASCENDANT_PACKLEADER, "Ascendant Packleader", "{G}", &["Wolf"], 2, 1)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: Some(control_at_least(
                ObjectFilter::permanent().you_control().min_mana_value(4),
                1,
            )),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().min_mana_value(4)),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Whenever you cast a spell with mana value 4 or greater, put a +1/+1 counter on this creature."),
        )
}
