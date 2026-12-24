use crate::helpers::*;
use crate::ids::MINWU_WHITE_MAGE;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Lifelink, Vigilance},
    Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Minwu, White Mage: Vigilance, lifelink
// Whenever you gain life, put a +1/+1 counter on each Cleric you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINWU_WHITE_MAGE,
        "Minwu, White Mage",
        "{3}{W}{W}",
        &["Human", "Cleric"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Vigilance, Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            put_counters(
                Objects::Matching(ObjectFilter::permanent().subtype("Cleric").you_control()),
                CounterKind::PlusOnePlusOne,
                1,
            ),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on each Cleric you control."),
    )
}
