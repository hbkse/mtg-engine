use crate::helpers::*;
use crate::ids::VARCHILDS_CRUSADER;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Varchild's Crusader: {0}: This creature can't be blocked this turn except by Walls. Sacrifice this creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VARCHILDS_CRUSADER,"Varchild's Crusader","{3}{R}",&["Human","Knight"],3,2)
.with_ability(Ability::activated(vec![mana("{0}")], vec![], Effect::seq(vec![Effect::restrict(Objects::This, Restriction::CantBeBlockedBy(ObjectFilter::creature().not_subtype("Wall"))), at_next_end_step(Effect::sacrifice(Objects::This))])).with_text("{0}: This creature can't be blocked this turn except by Walls. Sacrifice this creature at the beginning of the next end step."))
}
