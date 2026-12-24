use crate::helpers::*;
use crate::ids::FEATHERBRAINED_FILCHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Featherbrained Filcher: Flying
// When this creature leaves the battlefield, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEATHERBRAINED_FILCHER,
        "Featherbrained Filcher",
        "{W}",
        &["Bird", "Mutant"],
        0,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::create_tokens(token("tmt", token_ids::FOOD), 1),
        )
        .with_text("When this creature leaves the battlefield, create a Food token."),
    )
}
