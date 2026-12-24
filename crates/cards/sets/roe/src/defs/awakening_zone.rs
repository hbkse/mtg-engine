use crate::helpers::*;
use crate::ids::AWAKENING_ZONE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Awakening Zone: At the beginning of your upkeep, you may create a 0/1 colorless Eldrazi Spawn creature token. It has "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AWAKENING_ZONE, "Awakening Zone", "{2}{G}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::create_tokens(token("roe", crate::token_ids::ELDRAZI_SPAWN), 1)),
            },
        )
        .with_text("At the beginning of your upkeep, you may create a 0/1 colorless Eldrazi Spawn creature token. It has \"Sacrifice this token: Add {C}.\""),
    )
}
