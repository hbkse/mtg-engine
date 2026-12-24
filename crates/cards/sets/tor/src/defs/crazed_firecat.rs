use crate::ids::CRAZED_FIRECAT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Crazed Firecat: When this creature enters, flip a coin until you lose a flip. Put a +1/+1 counter on this creature for each flip you won.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRAZED_FIRECAT, "Crazed Firecat", "{5}{R}{R}", &["Elemental", "Cat"], 4, 4)
    .with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::seq(vec![
  Effect::flip_coins_until_lost(PlayerRef::Controller).named("won"),
  Effect::PutCounters { on: Objects::This, counter: CounterKind::PlusOnePlusOne, count: Amount::named("won") },
  ])).with_text("When this creature enters, flip a coin until you lose a flip. Put a +1/+1 counter on this creature for each flip you won."))
}
