use crate::helpers::*;
use crate::ids::WEAPONS_MANUFACTURING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Weapons Manufacturing: Whenever a nontoken artifact you control enters, create a colorless artifact token named Munitions with "When this token leaves the battlefield, it deals 2 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WEAPONS_MANUFACTURING, "Weapons Manufacturing", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .token(false),
                ),
                vec![],
                Effect::create_tokens(token("eoe", token_ids::MUNITIONS), 1),
            )
            .with_text("Whenever a nontoken artifact you control enters, create a colorless artifact token named Munitions with \"When this token leaves the battlefield, it deals 2 damage to any target.\""),
        )
}
