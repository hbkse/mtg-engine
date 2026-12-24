use crate::helpers::*;
use crate::ids::SPROUT_SWARM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sprout Swarm: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    // Future Sight has no token set; the Saproling shows Dominaria United's.
    CardDefinition::instant(SPROUT_SWARM, "Sprout Swarm", "{1}{G}")
        .with_keywords(&[Keyword::Convoke])
        .with_ability(Ability::buyback("{3}"))
        .spell(
            vec![],
            Effect::create_tokens(token("dmu", token_ids::SAPROLING), 1),
        )
}
