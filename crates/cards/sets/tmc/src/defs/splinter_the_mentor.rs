use crate::helpers::*;
use crate::ids::SPLINTER_THE_MENTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Splinter, the Mentor: Menace
// Whenever Splinter or another nontoken creature you control leaves the battlefield, create a Mutagen token.
// Partner—Character select (You can have two commanders if both have this ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPLINTER_THE_MENTOR,
        "Splinter, the Mentor",
        "{1}{B}",
        &["Mutant", "Ninja", "Rat"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace, Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_leaves(),
                Trigger::leaves_battlefield(creatures_you_control().token(false).other()),
            ]),
            vec![],
            Effect::create_tokens(token("tmc", token_ids::MUTAGEN), 1),
        )
        .with_text("Whenever Splinter or another nontoken creature you control leaves the battlefield, create a Mutagen token."),
    )
}
