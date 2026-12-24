use crate::helpers::*;
use crate::ids::ROAR_OF_THE_WURM;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Roar of the Wurm: Create a 6/6 green Wurm creature token.
// Flashback {3}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROAR_OF_THE_WURM, "Roar of the Wurm", "{6}{G}")
        .spell(
            vec![],
            Effect::create_tokens(token("m12", token_ids::WURM_6_6_GREEN), 1),
        )
        .with_ability(Ability::flashback("{3}{G}"))
}
