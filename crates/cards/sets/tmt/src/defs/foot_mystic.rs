use crate::helpers::*;
use crate::ids::FOOT_MYSTIC;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Foot Mystic: Lifelink
// Disappear — When this creature enters, if a permanent left the battlefield under your control this turn, create a 1/1 black Ninja creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOOT_MYSTIC,
        "Foot Mystic",
        "{3}{B}",
        &["Human", "Ninja", "Warlock"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            disappear(),
            vec![],
            Effect::create_tokens(token("tmt", token_ids::NINJA_1_1_BLACK), 1),
        )
        .with_text("Disappear — When this creature enters, if a permanent left the battlefield under your control this turn, create a 1/1 black Ninja creature token."),
    )
}
