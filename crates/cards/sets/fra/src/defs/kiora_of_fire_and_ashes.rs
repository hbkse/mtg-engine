use crate::helpers::*;
use crate::ids::KIORA_OF_FIRE_AND_ASHES;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kiora of Fire and Ashes: When Kiora enters, create a 5/5 red Dragon creature token with flying. {8}: Create a 5/5 red Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KIORA_OF_FIRE_AND_ASHES,
        "Kiora of Fire and Ashes",
        "{4}{R}{R}",
        &["Merfolk", "Noble"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("fra", token_ids::DRAGON_5_5_RED),
            1,
        ))
        .with_text("When Kiora enters, create a 5/5 red Dragon creature token with flying."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{8}")],
            vec![],
            Effect::create_tokens(token("fra", token_ids::DRAGON_5_5_RED), 1),
        )
        .with_text("{8}: Create a 5/5 red Dragon creature token with flying."),
    )
}
