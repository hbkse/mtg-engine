use crate::helpers::*;
use crate::ids::DRAGONLAIR_SPIDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Dragonlair Spider: Reach
// Whenever an opponent casts a spell, create a 1/1 green Insect creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONLAIR_SPIDER,
        "Dragonlair Spider",
        "{2}{R}{R}{G}{G}",
        &["Spider"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            Effect::create_tokens(token("cn2", token_ids::INSECT_1_1_GREEN), 1),
        )
        .with_text("Whenever an opponent casts a spell, create a 1/1 green Insect creature token."),
    )
}
