use crate::helpers::*;
use crate::ids::VALOROUS_STEED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Valorous Steed: Vigilance (Attacking doesn't cause this creature to tap.)
// When this creature enters, create a 2/2 white Knight creature token with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALOROUS_STEED,
        "Valorous Steed",
        "{4}{W}",
        &["Unicorn"],
        3,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("m21", token_ids::KNIGHT_2_2_WHITE_VIGILANCE),
            1,
        ))
        .with_text(
            "When this creature enters, create a 2/2 white Knight creature token with vigilance.",
        ),
    )
}
