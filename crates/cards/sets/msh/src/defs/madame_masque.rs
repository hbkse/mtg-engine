use crate::helpers::*;
use crate::ids::MADAME_MASQUE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Madame Masque: When Madame Masque enters, she connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
// Whenever you draw your second card each turn, create a 2/1 black Villain creature token with menace. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MADAME_MASQUE,
        "Madame Masque",
        "{4}{B}",
        &["Human", "Villain"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::connive())
            .with_text("When Madame Masque enters, she connives."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::create_tokens(token("msh", token_ids::VILLAIN), 1),
        )
        .with_text("Whenever you draw your second card each turn, create a 2/1 black Villain creature token with menace."),
    )
}
