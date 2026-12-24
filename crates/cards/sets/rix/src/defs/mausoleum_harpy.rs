use crate::helpers::*;
use crate::ids::MAUSOLEUM_HARPY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::object::CounterKind;

// Mausoleum Harpy: Flying
// Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// Whenever another creature you control dies, if you have the city's blessing, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAUSOLEUM_HARPY,
        "Mausoleum Harpy",
        "{4}{B}",
        &["Harpy"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ascend())
    .with_ability(
        Ability::triggered_if(
            Trigger::dies(creatures_you_control().other()),
            Condition::citys_blessing(),
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("Whenever another creature you control dies, if you have the city's blessing, put a +1/+1 counter on this creature."),
    )
}
