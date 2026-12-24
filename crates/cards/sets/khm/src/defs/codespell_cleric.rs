use crate::helpers::*;
use crate::ids::CODESPELL_CLERIC;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Codespell Cleric: Vigilance
// When this creature enters, if it was the second spell you cast this turn, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CODESPELL_CLERIC,
        "Codespell Cleric",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        // Rules 603.4 / 400.7d: an intervening "if" about the spell it was.
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().nth_spell_this_turn(2),
            },
            vec![TargetSpec::object(ObjectFilter::creature())],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("When this creature enters, if it was the second spell you cast this turn, put a +1/+1 counter on target creature."),
    )
}
