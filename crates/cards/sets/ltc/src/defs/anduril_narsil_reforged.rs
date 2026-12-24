use crate::helpers::*;
use crate::ids::ANDURIL_NARSIL_REFORGED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Andúril, Narsil Reforged: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// Whenever equipped creature attacks, put a +1/+1 counter on each creature you control. If you have the city's blessing, put two +1/+1 counters on each creature you control instead.
// Equip {3}
pub fn card() -> CardDefinition {
    let counters = |n| {
        put_counters(
            Objects::Matching(creatures_you_control()),
            CounterKind::PlusOnePlusOne,
            n,
        )
    };
    CardDefinition::equipment(
        ANDURIL_NARSIL_REFORGED,
        "Andúril, Narsil Reforged",
        "{2}",
        "{3}",
    )
    .legendary()
    .with_ability(Ability::ascend())
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::if_else(Condition::citys_blessing(), counters(2), counters(1)),
        )
        .with_text("Whenever equipped creature attacks, put a +1/+1 counter on each creature you control. If you have the city's blessing, put two +1/+1 counters on each creature you control instead."),
    )
}
