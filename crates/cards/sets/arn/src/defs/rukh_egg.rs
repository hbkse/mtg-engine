use crate::helpers::*;
use crate::ids::RUKH_EGG;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Rukh Egg: When this creature dies, create a 4/4 red Bird creature token with flying at the beginning of the next end step.
pub fn card() -> CardDefinition {
    // No Scryfall token set prints a 4/4 red Bird with flying: the token is
    // made as the text describes it (rule 111.4).
    let bird = CardDefinition::creature_token("Bird", &[Color::Red], &["Bird"], 4, 4)
        .with_keywords(&[Keyword::Flying]);
    CardDefinition::creature(RUKH_EGG, "Rukh Egg", "{3}{R}", &["Bird", "Egg"], 0, 3).with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            // Rule 603.7a: a delayed triggered ability.
            at_next_end_step(Effect::create_tokens(bird, 1)),
        )
        .with_text("When this creature dies, create a 4/4 red Bird creature token with flying at the beginning of the next end step."),
    )
}
