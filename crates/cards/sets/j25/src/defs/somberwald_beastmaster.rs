use crate::helpers::*;
use crate::ids::SOMBERWALD_BEASTMASTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Somberwald Beastmaster: When this creature enters, create a 2/2 green Wolf creature token, a 3/3 green Beast creature token, and a 4/4 green Beast creature token.
// Creature tokens you control have deathtouch. (Any amount of damage they deal to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOMBERWALD_BEASTMASTER,
        "Somberwald Beastmaster",
        "{6}{G}",
        &["Human", "Ranger"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(
            Effect::create_together(vec![Effect::create_tokens(
                    token("mid", token_ids::WOLF_2_2_GREEN),
                    1,
                ),Effect::create_tokens(token("c21", token_ids::BEAST_3_3_GREEN), 1),Effect::create_tokens(token("c21", token_ids::BEAST_4_4_GREEN), 1)]),
        )
        .with_text("When this creature enters, create a 2/2 green Wolf creature token, a 3/3 green Beast creature token, and a 4/4 green Beast creature token."),
    )
    .with_ability(Ability::grant(
        creatures_you_control().token(true),
        Keyword::Deathtouch,
    ))
}
