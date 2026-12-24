use crate::helpers::*;
use crate::ids::PHOTOSYNTHETIC_PHYSICIAN;
use crate::token_ids;
use mtg_engine_core::ability::{Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Photosynthetic Physician: Reach
// {G}, Exile this card from your graveyard: Create a 1/1 red Officer creature token. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHOTOSYNTHETIC_PHYSICIAN,
        "Photosynthetic Physician",
        "{4}{G}",
        &["Plant", "Doctor"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        from_graveyard(
            vec![mana("{G}"), Cost::ExileThis],
            vec![],
            Effect::create_tokens(token("trk", token_ids::OFFICER), 1),
            true,
        )
        .with_text("{G}, Exile this card from your graveyard: Create a 1/1 red Officer creature token. Activate only as a sorcery."),
    )
}
