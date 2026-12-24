use crate::helpers::*;
use crate::ids::CALL_THE_SKYBREAKER;
use crate::token_ids::ELEMENTAL_5_5_BLUE_RED;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Call the Skybreaker: Create a 5/5 blue and red Elemental creature token with flying.
// Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CALL_THE_SKYBREAKER, "Call the Skybreaker", "{5}{U/R}{U/R}")
        .with_ability(Ability::retrace())
        .spell(
            vec![],
            Effect::create_tokens(token("eve", ELEMENTAL_5_5_BLUE_RED), 1),
        )
}
