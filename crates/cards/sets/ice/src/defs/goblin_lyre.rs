use crate::helpers::*;
use crate::ids::GOBLIN_LYRE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Goblin Lyre: Sacrifice this artifact: Flip a coin. If you win the flip, this artifact deals damage to target opponent or planeswalker equal to the number of creatures you control. If you lose the flip, this artifact deals damage to you equal to the number of creatures that opponent or that planeswalker's controller controls.
pub fn card() -> CardDefinition {
    let creatures = |whose| count(ObjectFilter::creature().controlled_by(whose));
    CardDefinition::artifact(GOBLIN_LYRE,"Goblin Lyre","{3}")
.with_ability(Ability::activated(vec![Cost::SacrificeThis], vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![TargetFilter::Player(ControllerFilter::Opponent), TargetFilter::Object(planeswalker())]))], Effect::flip_coin(Some(Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: creatures(ControllerFilter::You) }), Some(Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Controller), amount: creatures(ControllerFilter::TargetPlayerOrController(0)) }))).with_text("Sacrifice this artifact: Flip a coin. If you win the flip, this artifact deals damage to target opponent or planeswalker equal to the number of creatures you control. If you lose the flip, this artifact deals damage to you equal to the number of creatures that opponent or that planeswalker's controller controls."))
}
