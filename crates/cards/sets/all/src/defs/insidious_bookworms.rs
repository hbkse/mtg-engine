use crate::helpers::ice_age::may_pay;
use crate::helpers::*;
use crate::ids::INSIDIOUS_BOOKWORMS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Insidious Bookworms: When this creature dies, you may pay {1}{B}. If you do, target player discards a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INSIDIOUS_BOOKWORMS,"Insidious Bookworms","{B}",&["Worm"],1,1)
.with_ability(Ability::triggered(Trigger::this_dies(), vec![TargetSpec::player()], may_pay("{1}{B}", Effect::DiscardAtRandom { player: PlayerRef::Target(0), count: Amount::Fixed(1) })).with_text("When this creature dies, you may pay {1}{B}. If you do, target player discards a card at random."))
}
