use crate::helpers::*;
use crate::ids::SPIDER_GIRL_LEGACY_HERO;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Spider-Girl, Legacy Hero: During your turn, Spider-Girl has flying.
// When Spider-Girl leaves the battlefield, create a 1/1 green and white Human Citizen creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_GIRL_LEGACY_HERO,
        "Spider-Girl, Legacy Hero",
        "{G}{W}",
        &["Spider", "Human", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::create_tokens(token("spm", token_ids::HUMAN_CITIZEN), 1),
        )
        .with_text("When Spider-Girl leaves the battlefield, create a 1/1 green and white Human Citizen creature token."),
    )
}
