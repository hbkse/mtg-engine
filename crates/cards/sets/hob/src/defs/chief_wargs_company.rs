use crate::helpers::*;
use crate::ids::CHIEF_WARGS_COMPANY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Chief Warg's Company: Trample
// This creature can't attack unless you control two or more other Wolves.
// At the beginning of your upkeep, create a 2/2 green Wolf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHIEF_WARGS_COMPANY,
        "Chief Warg's Company",
        "{1}{B}{G}",
        &["Wolf"],
        5,
        3,
    )
    .with_keywords(&[Trample])
    // Rule 508.1c: "can't attack unless ..." is a restriction while the
    // condition doesn't hold.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(control_at_least(
            ObjectFilter::permanent().subtype("Wolf").other(),
            2,
        ))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::create_tokens(token("hob", token_ids::WOLF_2_2_GREEN), 1),
        )
        .with_text("At the beginning of your upkeep, create a 2/2 green Wolf creature token."),
    )
}
