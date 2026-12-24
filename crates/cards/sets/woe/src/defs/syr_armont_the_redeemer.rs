use crate::helpers::*;
use crate::ids::SYR_ARMONT_THE_REDEEMER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Syr Armont, the Redeemer: When Syr Armont enters, create a Monster Role token attached to another target creature you control.
// Enchanted creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYR_ARMONT_THE_REDEEMER,
        "Syr Armont, the Redeemer",
        "{3}{G}{W}",
        &["Human", "Knight"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control().other())],
            create_role(token_ids::MONSTER, Objects::Target(0)),
        )
        .with_text("When Syr Armont enters, create a Monster Role token attached to another target creature you control."),
    )
    .with_ability(Ability::anthem(creatures_you_control().enchanted(true), 1, 1))
}
