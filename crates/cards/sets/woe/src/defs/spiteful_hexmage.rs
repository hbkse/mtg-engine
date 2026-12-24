use crate::helpers::*;
use crate::ids::SPITEFUL_HEXMAGE;
use crate::token_ids::CURSED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spiteful Hexmage: When this creature enters, create a Cursed Role token attached to target creature you control. (If you control another Role on it, put that one into the graveyard. Enchanted creature is 1/1.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPITEFUL_HEXMAGE,
        "Spiteful Hexmage",
        "{B}",
        &["Human", "Warlock"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            create_role(CURSED, Objects::Target(0)),
        )
        .with_text("When this creature enters, create a Cursed Role token attached to target creature you control."),
    )
}
