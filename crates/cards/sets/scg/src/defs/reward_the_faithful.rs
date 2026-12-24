use crate::helpers::*;
use crate::ids::REWARD_THE_FAITHFUL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Reward the Faithful: Any number of target players each gain life equal to the greatest mana value among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REWARD_THE_FAITHFUL, "Reward the Faithful", "{W}").spell(
        vec![TargetSpec::player().any_number()],
        Effect::GainLife {
            player: PlayerRef::EachTargetPlayer,
            amount: greatest_mana_value(),
        },
    )
}
