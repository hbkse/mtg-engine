use crate::helpers::{from_graveyard, mana, token};
use crate::ids::LEERING_ONLOOKER;
use crate::token_ids;
use mtg_engine_core::ability::{Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Leering Onlooker: Flying
// {2}{B}{B}, Exile this card from your graveyard: Create two tapped 1/1 black Bat creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LEERING_ONLOOKER, "Leering Onlooker", "{1}{B}", &["Vampire"], 1, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            from_graveyard(
                vec![mana("{2}{B}{B}"), Cost::ExileThis],
                vec![],
                Effect::create_tokens(token("mkm", token_ids::BAT_1_1_BLACK), 2).tokens_tapped(),
                false,
            )
            .with_text("{2}{B}{B}, Exile this card from your graveyard: Create two tapped 1/1 black Bat creature tokens with flying."),
        )
}
