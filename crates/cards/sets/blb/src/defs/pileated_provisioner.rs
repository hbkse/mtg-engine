use crate::helpers::*;
use crate::ids::PILEATED_PROVISIONER;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Pileated Provisioner: Flying
// When this creature enters, put a +1/+1 counter on target creature you control without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PILEATED_PROVISIONER,
        "Pileated Provisioner",
        "{4}{W}",
        &["Bird", "Scout"],
        3,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(
                creatures_you_control().without_keyword(Flying),
            )],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature you control without flying."),
    )
}
