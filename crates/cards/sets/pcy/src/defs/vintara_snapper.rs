use crate::helpers::*;
use crate::ids::VINTARA_SNAPPER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Vintara Snapper: This creature has shroud as long as you control no untapped lands. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VINTARA_SNAPPER,
        "Vintara Snapper",
        "{G}{G}",
        &["Turtle"],
        2,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(you_control_one(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .tapped(false),
        ))),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Shroud)),
        },
    ))
}
