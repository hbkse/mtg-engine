use crate::helpers::*;
use crate::ids::SAVAGE_CONCEPTION;
use crate::token_ids::BEAST_3_3_GREEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Savage Conception: Create a 3/3 green Beast creature token.
// Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SAVAGE_CONCEPTION, "Savage Conception", "{3}{G}{G}")
        .with_ability(Ability::retrace())
        .spell(
            vec![],
            Effect::create_tokens(token("eve", BEAST_3_3_GREEN), 1),
        )
}
