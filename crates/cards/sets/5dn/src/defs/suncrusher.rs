use crate::helpers::*;
use crate::ids::SUNCRUSHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Suncrusher: Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.)
// {4}, {T}, Remove a +1/+1 counter from this creature: Destroy target creature.
// {2}, Remove a +1/+1 counter from this creature: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUNCRUSHER, "Suncrusher", "{9}", &["Construct"], 3, 3)
.also_type(CardType::Artifact)
.sunburst()
.with_ability(Ability::activated(vec![mana("{4}"), Cost::Tap, Cost::RemoveCounters { counter: CounterKind::PlusOnePlusOne, count: 1 }], vec![TargetSpec::creature()], Effect::Destroy(Objects::Target(0))).with_text("{4}, {T}, Remove a +1/+1 counter from this creature: Destroy target creature."))
.with_ability(Ability::activated(vec![mana("{2}"), Cost::RemoveCounters { counter: CounterKind::PlusOnePlusOne, count: 1 }], vec![], Effect::ReturnToHand(Objects::This)).with_text("{2}, Remove a +1/+1 counter from this creature: Return this creature to its owner's hand."))
}
