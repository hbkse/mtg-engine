use crate::helpers::*;
use crate::ids::ANURID_BRUSHHOPPER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Anurid Brushhopper: Discard two cards: Exile this creature. Return it to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANURID_BRUSHHOPPER, "Anurid Brushhopper", "{1}{G}{W}", &["Frog", "Beast"], 3, 4)
    .with_ability(Ability::activated(vec![Cost::discard_cards(ObjectFilter::card_in_hand(), 2, vec![])], vec![], Effect::seq(vec![
  Effect::exile(Objects::This).named("exiled"),
  at_next_end_step(Effect::PutOntoBattlefield { what: Objects::named("exiled"), owner_controls: true, tapped: false, counters: vec![], under: None, attached_to: None }),
  ])).with_text("Discard two cards: Exile this creature. Return it to the battlefield under its owner's control at the beginning of the next end step."))
}
