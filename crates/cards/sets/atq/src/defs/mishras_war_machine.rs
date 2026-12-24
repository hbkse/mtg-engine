use crate::ids::MISHRAS_WAR_MACHINE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::event::{EventFilter, Window};

// Mishra's War Machine: Banding (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
// At the beginning of your upkeep, this creature deals 3 damage to you unless you discard a card. If it deals damage to you this way, tap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MISHRAS_WAR_MACHINE, "Mishra's War Machine", "{7}", &["Juggernaut"], 5, 5).also_type(CardType::Artifact).with_keywords(&[Keyword::Banding]).with_ability(
 // Rule 118.12: "unless you discard a card".
 Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PayOrElse {
  payer: PlayerRef::Controller, cost: ResolutionCost::Discard { count: 1 }, then: None,
  otherwise: Some(Box::new(Effect::seq(vec![
   Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Controller), amount: Amount::Fixed(3) },
   Effect::when(Condition::AmountAtLeast { amount: Amount::CountEvents { event: EventFilter::player_dealt_damage(Who::You, None), window: Window::ThisResolution }, n: 1 }, Effect::Tap(Objects::This)),
  ]))),
 }).with_text("At the beginning of your upkeep, this creature deals 3 damage to you unless you discard a card. If it deals damage to you this way, tap it."))
}
