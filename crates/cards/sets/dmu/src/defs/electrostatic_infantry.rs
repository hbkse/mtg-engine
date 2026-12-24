use crate::helpers::*;
use crate::ids::ELECTROSTATIC_INFANTRY;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Electrostatic Infantry: Trample
// Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELECTROSTATIC_INFANTRY,
        "Electrostatic Infantry",
        "{1}{R}",
        &["Dwarf", "Wizard"],
        1,
        2,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature.",
        ),
    )
}
