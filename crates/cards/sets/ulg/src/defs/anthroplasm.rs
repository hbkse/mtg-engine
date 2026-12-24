use crate::helpers::*;
use crate::ids::ANTHROPLASM;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Anthroplasm: This creature enters with two +1/+1 counters on it.
// {X}, {T}: Remove all +1/+1 counters from this creature and put X +1/+1 counters on it.
pub fn card() -> CardDefinition {
    let counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(ANTHROPLASM, "Anthroplasm", "{2}{U}{U}", &["Shapeshifter"], 0, 0)
.with_ability(Ability::Static(StaticAbility::EntersWithCounters { filter: ObjectFilter::attached_self(), counter: CounterKind::PlusOnePlusOne, count: Amount::Fixed(2), condition: None }))
.with_ability(Ability::activated(vec![mana("{X}"), Cost::Tap], vec![], Effect::seq(vec![Effect::RemoveCounters { from: Objects::This, counter: CounterKind::PlusOnePlusOne, count: counters() }, Effect::PutCounters { on: Objects::This, counter: CounterKind::PlusOnePlusOne, count: Amount::X }])).with_text("{X}, {T}: Remove all +1/+1 counters from this creature and put X +1/+1 counters on it."))
}
