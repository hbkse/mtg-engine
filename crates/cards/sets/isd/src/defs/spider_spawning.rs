use crate::helpers::*;
use crate::ids::SPIDER_SPAWNING;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Spider Spawning: Create a 1/2 green Spider creature token with reach for each creature card in your graveyard.
// Flashback {6}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPIDER_SPAWNING, "Spider Spawning", "{4}{G}")
        .with_ability(Ability::flashback("{6}{B}"))
        .spell(
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("isd", token_ids::SPIDER_1_2_GREEN),
                count(creature_card_in_your_graveyard()),
            ),
        )
}
