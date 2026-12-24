use crate::ids::HONORS_REWARD;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Honor's Reward: You gain 4 life. Bolster 2. (Choose a creature with the least toughness among creatures you control and put two +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(HONORS_REWARD, "Honor's Reward", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_life(4),
            Effect::bolster(Amount::Fixed(2)),
        ]),
    )
}
