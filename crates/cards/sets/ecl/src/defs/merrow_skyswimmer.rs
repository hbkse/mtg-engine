use crate::helpers::token;
use crate::ids::MERROW_SKYSWIMMER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Merrow Skyswimmer: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Flying, vigilance
// When this creature enters, create a 1/1 white and blue Merfolk creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERROW_SKYSWIMMER,
        "Merrow Skyswimmer",
        "{3}{W/U}{W/U}",
        &["Merfolk", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Convoke, Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("ecl", token_ids::MERFOLK_1_1_WHITE_BLUE),
            1,
        ))
        .with_text(
            "When this creature enters, create a 1/1 white and blue Merfolk creature token.",
        ),
    )
}
