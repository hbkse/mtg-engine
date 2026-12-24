use crate::helpers::*;
use crate::ids::RISE_OF_THE_ANTS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rise of the Ants: Create two 3/3 green Insect creature tokens. You gain 2 life.
// Flashback {6}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RISE_OF_THE_ANTS, "Rise of the Ants", "{4}{G}{G}")
        .with_ability(Ability::flashback("{6}{G}{G}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("mid", token_ids::INSECT_3_3_GREEN), 2),
                Effect::gain_life(2),
            ]),
        )
}
