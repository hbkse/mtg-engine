use crate::helpers::*;
use crate::ids::DRAGON_ROOST;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dragon Roost: {5}{R}{R}: Create a 5/5 red Dragon creature token with flying. (It can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DRAGON_ROOST, "Dragon Roost", "{4}{R}{R}").with_ability(
        Ability::activated(
            vec![mana("{5}{R}{R}")],
            vec![],
            Effect::create_tokens(token("10e", token_ids::DRAGON_5_5_RED), 1),
        )
        .with_text("{5}{R}{R}: Create a 5/5 red Dragon creature token with flying."),
    )
}
