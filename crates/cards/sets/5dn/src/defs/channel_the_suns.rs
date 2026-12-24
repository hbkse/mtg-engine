use crate::helpers::*;
use crate::ids::CHANNEL_THE_SUNS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;

// Channel the Suns: Add {W}{U}{B}{R}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHANNEL_THE_SUNS, "Channel the Suns", "{3}{G}")
        .spell(vec![], Effect::produce(ManaProduce::Fixed(all_colors())))
}
