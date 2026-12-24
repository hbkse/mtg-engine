use crate::helpers::*;
use crate::ids::KEEPER_OF_TRESSERHORN;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Keeper of Tresserhorn: Whenever this creature attacks and isn't blocked, it assigns no combat damage this turn and defending player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KEEPER_OF_TRESSERHORN,"Keeper of Tresserhorn","{5}{B}",&["Avatar"],6,6)
.with_ability(Ability::triggered(Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()), vec![], Effect::seq(vec![Effect::restrict(Objects::This, Restriction::AssignsNoCombatDamage), lose(2, PlayerRef::DefendingPlayer)])).with_text("Whenever this creature attacks and isn't blocked, it assigns no combat damage this turn and defending player loses 2 life."))
}
