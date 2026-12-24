use crate::helpers::*;
use crate::ids::SHADOWBEAST_SIGHTING;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Shadowbeast Sighting: Create a 4/4 green Beast creature token.
// Flashback {6}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHADOWBEAST_SIGHTING, "Shadowbeast Sighting", "{3}{G}")
        .with_ability(Ability::flashback("{6}{G}"))
        .spell(
            vec![],
            Effect::create_tokens(token("mid", token_ids::BEAST_4_4_GREEN), 1),
        )
}
