use crate::helpers::*;
use crate::ids::RUSHWOOD_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Rushwood Elemental: Trample
// At the beginning of your upkeep, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUSHWOOD_ELEMENTAL,
        "Rushwood Elemental",
        "{G}{G}{G}{G}{G}",
        &["Elemental"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Optional {
                effect: Box::new(put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1)),
            },
        )
        .with_text(
            "At the beginning of your upkeep, you may put a +1/+1 counter on this creature.",
        ),
    )
}
