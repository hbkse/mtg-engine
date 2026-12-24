use crate::helpers::*;
use crate::ids::PALADIN_OF_THE_BLOODSTAINED;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Paladin of the Bloodstained: When this creature enters, create a 1/1 white Vampire creature token with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PALADIN_OF_THE_BLOODSTAINED,
        "Paladin of the Bloodstained",
        "{3}{W}",
        &["Vampire", "Knight"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("xln", token_ids::VAMPIRE_1_1_WHITE),
            1,
        ))
        .with_text(
            "When this creature enters, create a 1/1 white Vampire creature token with lifelink.",
        ),
    )
}
