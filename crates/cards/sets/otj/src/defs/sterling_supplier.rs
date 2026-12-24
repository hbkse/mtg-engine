use crate::helpers::*;
use crate::ids::STERLING_SUPPLIER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Sterling Supplier: Flying
// When this creature enters, put a +1/+1 counter on another target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STERLING_SUPPLIER,
        "Sterling Supplier",
        "{4}{W}",
        &["Bird", "Soldier"],
        3,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control().other()],
            plus_counter(0),
        )
        .with_text("When this creature enters, put a +1/+1 counter on another target creature you control."),
    )
}
