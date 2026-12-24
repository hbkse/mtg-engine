use crate::helpers::*;
use crate::ids::REDTOOTH_GENEALOGIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Redtooth Genealogist: When this creature enters, create a Royal Role token attached to another target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REDTOOTH_GENEALOGIST,
        "Redtooth Genealogist",
        "{2}{G}",
        &["Elf", "Advisor"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control().other())],
            create_role(token_ids::ROYAL, Objects::Target(0)),
        )
        .with_text("When this creature enters, create a Royal Role token attached to another target creature you control."),
    )
}
