use crate::helpers::*;
use crate::ids::RENOWNED_WEAVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Renowned Weaver: {1}{G}, Sacrifice this creature: Create a 1/3 green Spider enchantment creature token with reach. (It can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RENOWNED_WEAVER,
        "Renowned Weaver",
        "{G}",
        &["Human", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::SacrificeThis],
            vec![],
            Effect::create_tokens(token("jou", token_ids::SPIDER_1_3_GREEN), 1),
        )
        .with_text("{1}{G}, Sacrifice this creature: Create a 1/3 green Spider enchantment creature token with reach. (It can block creatures with flying.)"),
    )
}
