use crate::helpers::*;
use crate::ids::GOBLIN_WARRENS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Goblin Warrens: {2}{R}, Sacrifice two Goblins: Create three 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    let goblin = || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Goblin"));
    CardDefinition::enchantment(GOBLIN_WARRENS, "Goblin Warrens", "{2}{R}").with_ability(
        Ability::activated(
            // Two sacrifices, each a different Goblin.
            vec![mana("{2}{R}"), goblin(), goblin()],
            vec![],
            Effect::create_tokens(token("10e", token_ids::GOBLIN_1_1_RED), 3),
        )
        .with_text("{2}{R}, Sacrifice two Goblins: Create three 1/1 red Goblin creature tokens."),
    )
}
