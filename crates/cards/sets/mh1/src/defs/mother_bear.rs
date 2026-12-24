use crate::helpers::*;
use crate::ids::MOTHER_BEAR;
use crate::token_ids;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mother Bear: {3}{G}{G}, Exile this card from your graveyard: Create two 2/2 green Bear creature tokens. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOTHER_BEAR, "Mother Bear", "{1}{G}", &["Bear"], 2, 2).with_ability(
        activated(
            vec![mana("{3}{G}{G}"), Cost::ExileThis],
            vec![],
            Effect::create_tokens(token("mh1", token_ids::BEAR_2_2_GREEN), 2),
            true,
            true,
            None,
        )
        .with_text("{3}{G}{G}, Exile this card from your graveyard: Create two 2/2 green Bear creature tokens. Activate only as a sorcery."),
    )
}
