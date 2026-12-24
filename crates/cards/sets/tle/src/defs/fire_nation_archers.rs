use crate::helpers::*;
use crate::ids::FIRE_NATION_ARCHERS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fire Nation Archers: Reach (This creature can block creatures with flying.)
// {5}: This creature deals 2 damage to each opponent. Create a 2/2 red Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_NATION_ARCHERS,
        "Fire Nation Archers",
        "{3}{R}",
        &["Human", "Archer"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::activated(
            vec![mana("{5}")],
            vec![],
            Effect::seq(vec![
                damage_each_opponent(2),
                Effect::create_tokens(token("tle", token_ids::SOLDIER_2_2_RED), 1),
            ]),
        )
        .with_text("{5}: This creature deals 2 damage to each opponent. Create a 2/2 red Soldier creature token."),
    )
}
