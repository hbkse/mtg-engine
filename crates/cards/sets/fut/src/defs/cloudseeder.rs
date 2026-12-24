use crate::helpers::*;
use crate::ids::CLOUDSEEDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cloudseeder: Flying
// {U}, {T}, Discard a card: Create a 1/1 blue Faerie creature token named Cloud Sprite. It has flying and "This token can block only creatures with flying."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUDSEEDER,
        "Cloudseeder",
        "{1}{U}",
        &["Faerie", "Spellshaper"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::create_tokens(token("tsr", token_ids::CLOUD_SPRITE), 1),
        )
        .with_text("{U}, {T}, Discard a card: Create a 1/1 blue Faerie creature token named Cloud Sprite. It has flying and \"This token can block only creatures with flying.\""),
    )
}
