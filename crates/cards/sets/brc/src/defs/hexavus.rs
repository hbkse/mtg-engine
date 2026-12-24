use crate::helpers::*;
use crate::ids::HEXAVUS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hexavus: Flying
// This creature enters with six +1/+1 counters on it.
// {1}, Remove a +1/+1 counter from this creature: Put a flying counter on another target creature.
// {1}, Remove a counter from another creature you control: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEXAVUS, "Hexavus", "{6}", &["Construct"], 0, 0)
.also_type(CardType::Artifact)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::Static(StaticAbility::EntersWithCounters {
    filter: ObjectFilter::attached_self(),
    counter: CounterKind::PlusOnePlusOne,
    count: Amount::Fixed(6),
    condition: None,
}))
.with_ability(Ability::activated(
    vec![mana("{1}"), Cost::remove_counters_from(ObjectFilter::attached_self(), CounterKind::PlusOnePlusOne, 1)],
    vec![TargetSpec::object(ObjectFilter::creature().other())],
    put_counters(Objects::Target(0), named("flying"), 1),
).with_text("{1}, Remove a +1/+1 counter from this creature: Put a flying counter on another target creature."))
.with_ability(Ability::activated(
    vec![mana("{1}"), Cost::remove_counters_from(creatures_you_control().other(), None, 1)],
    vec![],
    Effect::plus_one_counters_on_self(1),
).with_text("{1}, Remove a counter from another creature you control: Put a +1/+1 counter on this creature."))
}
