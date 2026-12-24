use crate::helpers::*;
use crate::ids::GOBLIN_TRENCHES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Goblin Trenches: {2}, Sacrifice a land: Create two 1/1 red and white Goblin Soldier creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GOBLIN_TRENCHES, "Goblin Trenches", "{1}{R}{W}").with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![],
            Effect::create_tokens(token("apc", token_ids::GOBLIN_SOLDIER), 2),
        )
        .with_text(
            "{2}, Sacrifice a land: Create two 1/1 red and white Goblin Soldier creature tokens.",
        ),
    )
}
