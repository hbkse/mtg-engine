use crate::ids::STROMGALD_SPY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Stromgald Spy: Whenever this creature attacks and isn't blocked, you may have defending player play with their hand revealed for as long as this creature remains on the battlefield. If you do, this creature assigns no combat damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STROMGALD_SPY,"Stromgald Spy","{3}{B}",&["Human","Rogue"],2,4)
.with_ability(Ability::triggered(Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()), vec![], Effect::Optional { effect: Box::new(Effect::seq(vec![Effect::ForAsLongAs { condition: ForAsLongAs::SourceRemainsOnBattlefield, effect: Box::new(Effect::GrantPlayerAbilities { player: PlayerRef::DefendingPlayer, abilities: vec![Ability::Static(StaticAbility::PlayWithHandRevealed)], about: None }) }, Effect::restrict(Objects::This, Restriction::AssignsNoCombatDamage)])) }).with_text("Whenever this creature attacks and isn't blocked, you may have defending player play with their hand revealed for as long as this creature remains on the battlefield. If you do, this creature assigns no combat damage this turn."))
}
