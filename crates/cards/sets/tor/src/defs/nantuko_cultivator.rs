use crate::ids::NANTUKO_CULTIVATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Nantuko Cultivator: When this creature enters, you may discard any number of land cards. Put that many +1/+1 counters on this creature and draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NANTUKO_CULTIVATOR, "Nantuko Cultivator", "{3}{G}", &["Insect", "Druid"], 2, 2)
    .with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::seq(vec![
  Effect::choose_any_number(PlayerRef::Controller, ObjectFilter::card_in_hand().you_own().with_type(CardType::Land)).named("chosen"),
  Effect::DiscardObjects(Objects::named("chosen")).named("discarded"),
  Effect::PutCounters { on: Objects::This, counter: CounterKind::PlusOnePlusOne, count: Amount::named("discarded") },
  Effect::DrawCards { player: PlayerRef::Controller, count: Amount::named("discarded") },
  ])).with_text("When this creature enters, you may discard any number of land cards. Put that many +1/+1 counters on this creature and draw that many cards."))
}
