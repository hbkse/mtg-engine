use crate::helpers::*;
use crate::ids::AKU_DJINN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Aku Djinn: Trample
// At the beginning of your upkeep, put a +1/+1 counter on each creature each opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AKU_DJINN, "Aku Djinn", "{3}{B}{B}", &["Djinn"], 5, 6)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PutCounters {
                    on: Objects::Matching(opponents_creatures()),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of your upkeep, put a +1/+1 counter on each creature each opponent controls."),
        )
}
