use crate::helpers::*;
use crate::ids::DEPTHS_OF_DESIRE;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Depths of Desire: Return target creature to its owner's hand. Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEPTHS_OF_DESIRE, "Depths of Desire", "{2}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::create_tokens(token("xln", token_ids::TREASURE), 1),
        ]),
    )
}
