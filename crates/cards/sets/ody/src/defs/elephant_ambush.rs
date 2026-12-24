use crate::helpers::*;
use crate::ids::ELEPHANT_AMBUSH;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Elephant Ambush: Create a 3/3 green Elephant creature token.
// Flashback {6}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ELEPHANT_AMBUSH, "Elephant Ambush", "{2}{G}{G}")
        .spell(
            vec![],
            Effect::create_tokens(token("tsb", token_ids::ELEPHANT_3_3_GREEN), 1),
        )
        .with_ability(Ability::flashback("{6}{G}{G}"))
}
