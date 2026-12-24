use crate::helpers::*;
use crate::ids::GALLANT_CAVALRY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Gallant Cavalry: Vigilance (Attacking doesn't cause this creature to tap.)
// When this creature enters, create a 2/2 white Knight creature token with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALLANT_CAVALRY,
        "Gallant Cavalry",
        "{3}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("m19", token_ids::KNIGHT_2_2_WHITE_VIGILANCE),
            1,
        ))
        .with_text(
            "When this creature enters, create a 2/2 white Knight creature token with vigilance.",
        ),
    )
}
