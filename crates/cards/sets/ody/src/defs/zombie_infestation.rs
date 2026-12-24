use crate::helpers::*;
use crate::ids::ZOMBIE_INFESTATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Zombie Infestation: Discard two cards: Create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ZOMBIE_INFESTATION, "Zombie Infestation", "{1}{B}").with_ability(
        Ability::activated(
            vec![Cost::DiscardCard, Cost::DiscardCard],
            vec![],
            Effect::create_tokens(token("m10", token_ids::ZOMBIE_2_2_BLACK), 1),
        )
        .with_text("Discard two cards: Create a 2/2 black Zombie creature token."),
    )
}
