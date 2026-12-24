use crate::helpers::*;
use crate::ids::ELGAUD_INQUISITOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Elgaud Inquisitor: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// When this creature dies, create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELGAUD_INQUISITOR,
        "Elgaud Inquisitor",
        "{3}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("dka", token_ids::SPIRIT_1_1_WHITE_FLYING),
            1,
        ))
        .with_text(
            "When this creature dies, create a 1/1 white Spirit creature token with flying.",
        ),
    )
}
