use crate::helpers::*;
use crate::ids::LILIANAS_MASTERY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Liliana's Mastery: Zombies you control get +1/+1.
// When this enchantment enters, create two 2/2 black Zombie creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LILIANAS_MASTERY, "Liliana's Mastery", "{3}{B}{B}")
        .with_ability(Ability::anthem(
            ObjectFilter::permanent().subtype("Zombie").you_control(),
            1,
            1,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("akh", token_ids::ZOMBIE_2_2_BLACK), 2),
            )
            .with_text(
                "When this enchantment enters, create two 2/2 black Zombie creature tokens.",
            ),
        )
}
