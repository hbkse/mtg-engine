use crate::helpers::*;
use crate::ids::STABLE_WORMHOLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Stable Wormhole: Whenever you attack, create a tapped Planet land token named New Planet with "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STABLE_WORMHOLE, "Stable Wormhole", "{2}{G}").with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::create_tokens(token("trk", token_ids::NEW_PLANET), 1).tokens_tapped(),
        )
        .with_text("Whenever you attack, create a tapped Planet land token named New Planet with \"{T}: Add one mana of any color.\""),
    )
}
