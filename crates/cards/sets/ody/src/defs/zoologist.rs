use crate::helpers::*;
use crate::ids::ZOOLOGIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Zoologist: {3}{G}, {T}: Reveal the top card of your library. If it's a creature card, put it onto the battlefield. Otherwise, put it into your graveyard.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(ZOOLOGIST, "Zoologist", "{3}{G}", &["Human", "Druid"], 1, 2)
    .with_ability(Ability::activated(vec![mana("{3}{G}"), Cost::Tap], vec![], Effect::seq(vec![
  Effect::Reveal(top()),
  Effect::if_else(Condition::Matches { what: top(), filter: ObjectFilter::card_in_library().with_type(CardType::Creature) }, Effect::put_onto_battlefield(top()), Effect::PutIntoGraveyard(top())),
  ])).with_text("{3}{G}, {T}: Reveal the top card of your library. If it's a creature card, put it onto the battlefield. Otherwise, put it into your graveyard."))
}
