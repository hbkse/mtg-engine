use crate::helpers::*;
use crate::ids::ZUKO_AVATAR_HUNTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Zuko, Avatar Hunter: Reach (This creature can block creatures with flying.)
// Whenever you cast a red spell, create a 2/2 red Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZUKO_AVATAR_HUNTER,
        "Zuko, Avatar Hunter",
        "{3}{R}{R}",
        &["Human", "Noble"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Red)),
            vec![],
            Effect::create_tokens(token("tle", token_ids::SOLDIER_2_2_RED), 1),
        )
        .with_text("Whenever you cast a red spell, create a 2/2 red Soldier creature token."),
    )
}
