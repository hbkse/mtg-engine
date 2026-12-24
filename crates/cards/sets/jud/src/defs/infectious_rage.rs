use crate::ids::INFECTIOUS_RAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Infectious Rage: Enchant creature
// Enchanted creature gets +2/-1.
// When enchanted creature dies, choose a creature at random this Aura can enchant. Return this card to the battlefield attached to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(INFECTIOUS_RAGE, "Infectious Rage", "{1}{R}", ObjectFilter::creature())
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, -1))
    .with_ability(Ability::triggered(Trigger::dies(ObjectFilter::attached()), vec![], Effect::seq(vec![
  // Rules 303.4g / 701.3a: a creature this card could enchant.
  Effect::ChooseAtRandom { among: Objects::Matching(ObjectFilter::creature().attachable_by_all(Objects::This)), filter: ObjectFilter::creature().attachable_by_all(Objects::This), count: 1 }.named("chosen"),
  Effect::PutOntoBattlefield { what: Objects::This, owner_controls: false, tapped: false, counters: vec![], under: None, attached_to: Some(Objects::named("chosen")) },
  ])).with_text("When enchanted creature dies, choose a creature at random this Aura can enchant. Return this card to the battlefield attached to that creature."))
}
