use crate::helpers::*;
use crate::ids::GHOULCALLERS_HARVEST;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Ghoulcaller's Harvest: Create X 2/2 black Zombie creature tokens with decayed, where X is half the number of creature cards in your graveyard, rounded up. (A creature with decayed can't block. When it attacks, sacrifice it at end of combat.)
// Flashback {3}{B}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GHOULCALLERS_HARVEST, "Ghoulcaller's Harvest", "{B}{G}")
        .with_ability(Ability::flashback("{3}{B}{G}"))
        .spell(
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("mid", token_ids::ZOMBIE_2_2_BLACK_DECAYED),
                Amount::Half {
                    of: Box::new(count(creature_card_in_your_graveyard())),
                    round_up: true,
                },
            ),
        )
}
