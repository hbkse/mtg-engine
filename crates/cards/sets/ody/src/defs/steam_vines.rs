use crate::ids::STEAM_VINES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Steam Vines: Enchant land
// When enchanted land becomes tapped, destroy it and this Aura deals 1 damage to that land's controller. That player attaches this Aura to a land of their choice.
pub fn card() -> CardDefinition {
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    let that_player = PlayerRef::ControllerOf(That::Triggering);
    CardDefinition::aura(STEAM_VINES, "Steam Vines", "{1}{R}{R}", land())
    // Its controller is read as it last existed once it's destroyed. The Aura
    // is still on the battlefield while this resolves (704.3), so it can be
    // attached to the chosen land (701.3a).
    .with_ability(Ability::triggered(Trigger::becomes_tapped(ObjectFilter::attached()), vec![], Effect::seq(vec![
  Effect::Destroy(Objects::Triggering),
  Effect::damage(1, DamageTo::Players(that_player)),
  Effect::choose_objects(that_player, land(), 1).named("chosen"),
  Effect::Attach { what: Objects::This, to: Objects::named("chosen") },
  ])).with_text("When enchanted land becomes tapped, destroy it and this Aura deals 1 damage to that land's controller. That player attaches this Aura to a land of their choice."))
}
