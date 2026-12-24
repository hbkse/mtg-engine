use crate::helpers::*;
use crate::ids::PROTECTIVE_PARENTS;
use crate::token_ids::YOUNG_HERO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Protective Parents: When this creature dies, create a Young Hero Role token attached to up to one target creature you control. (If you control another Role on it, put that one into the graveyard. Enchanted creature has "Whenever this creature attacks, if its toughness is 3 or less, put a +1/+1 counter on it.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROTECTIVE_PARENTS,
        "Protective Parents",
        "{2}{W}",
        &["Human", "Peasant"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(ObjectFilter::creature().you_control()).optional()],
            create_role(YOUNG_HERO, Objects::Target(0)),
        )
        .with_text("When this creature dies, create a Young Hero Role token attached to up to one target creature you control."),
    )
}
