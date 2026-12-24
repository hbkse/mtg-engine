use crate::helpers::*;
use crate::ids::RESPLENDENT_GRIFFIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::object::CounterKind;

// Resplendent Griffin: Flying
// Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// Whenever this creature attacks, if you have the city's blessing, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESPLENDENT_GRIFFIN,
        "Resplendent Griffin",
        "{1}{W}{U}",
        &["Griffin"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ascend())
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::citys_blessing(),
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("Whenever this creature attacks, if you have the city's blessing, put a +1/+1 counter on it."),
    )
}
