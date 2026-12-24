use crate::helpers::*;
use crate::ids::EMBERETH_VETERAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Embereth Veteran: {1}, Sacrifice this creature: Create a Young Hero Role token attached to another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBERETH_VETERAN,
        "Embereth Veteran",
        "{R}",
        &["Human", "Knight"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeThis],
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            create_role(token_ids::YOUNG_HERO, Objects::Target(0)),
        )
        .with_text("{1}, Sacrifice this creature: Create a Young Hero Role token attached to another target creature."),
    )
}
