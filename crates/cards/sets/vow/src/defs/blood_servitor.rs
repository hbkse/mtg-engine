use crate::helpers::*;
use crate::ids::BLOOD_SERVITOR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Blood Servitor: When this creature enters, create a Blood token. (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_SERVITOR,
        "Blood Servitor",
        "{3}",
        &["Construct"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("vow", token_ids::BLOOD), 1))
            .with_text("When this creature enters, create a Blood token."),
    )
}
