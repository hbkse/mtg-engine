use crate::helpers::*;
use crate::ids::CENNS_ENLISTMENT;
use crate::token_ids::KITHKIN_SOLDIER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cenn's Enlistment: Create two 1/1 white Kithkin Soldier creature tokens.
// Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CENNS_ENLISTMENT, "Cenn's Enlistment", "{3}{W}")
        .with_ability(Ability::retrace())
        .spell(
            vec![],
            Effect::create_tokens(token("eve", KITHKIN_SOLDIER), 2),
        )
}
