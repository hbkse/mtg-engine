use crate::helpers::*;
use crate::ids::GROTESQUE_HYBRID;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Grotesque Hybrid: Whenever this creature deals combat damage to a creature, destroy that creature. It can't be regenerated.
// Discard a card: This creature gains flying and protection from green and from white until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GROTESQUE_HYBRID, "Grotesque Hybrid", "{4}{B}", &["Zombie"], 3, 3)
    .with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached_self(), Some(true), DamageRecipient::Creature), vec![], Effect::destroy_no_regeneration(Objects::Triggering)).with_text("Whenever this creature deals combat damage to a creature, destroy that creature. It can't be regenerated."))
    .with_ability(Ability::activated(vec![Cost::DiscardCard], vec![], Effect::seq(vec![
  Effect::gain_keyword(Objects::This, Keyword::Flying),
  Effect::gain_ability(Objects::This, protection_from(Color::Green)),
  Effect::gain_ability(Objects::This, protection_from(Color::White)),
  ])).with_text("Discard a card: This creature gains flying and protection from green and from white until end of turn."))
}
