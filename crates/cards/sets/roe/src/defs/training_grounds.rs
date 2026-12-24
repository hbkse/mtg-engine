use crate::helpers::*;
use crate::ids::TRAINING_GROUNDS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Training Grounds: Activated abilities of creatures you control cost {2} less to activate. This effect can't reduce the mana in that cost to less than one mana.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TRAINING_GROUNDS, "Training Grounds", "{U}")
        // Rules 602.2b / 601.2f / 118.7a: never below one mana.
        .with_ability(Ability::Static(
            StaticAbility::activation_cost_reduction(creatures_you_control(), Amount::Fixed(2))
                .leaving_at_least(1),
        ))
}
