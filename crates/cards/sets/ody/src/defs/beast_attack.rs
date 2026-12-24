use crate::helpers::*;
use crate::ids::BEAST_ATTACK;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Beast Attack: Create a 4/4 green Beast creature token.
// Flashback {2}{G}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BEAST_ATTACK, "Beast Attack", "{2}{G}{G}{G}")
        .spell(
            vec![],
            Effect::create_tokens(token("fdn", token_ids::BEAST_4_4_GREEN), 1),
        )
        .with_ability(Ability::flashback("{2}{G}{G}{G}"))
}
