use crate::helpers::*;
use crate::ids::SPINCRUSHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Spincrusher: Whenever this creature blocks, put a +1/+1 counter on it.
// Remove a +1/+1 counter from this creature: This creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPINCRUSHER, "Spincrusher", "{2}", &["Construct"], 0, 2)
.also_type(CardType::Artifact)
.with_ability(Ability::triggered(Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            }, vec![], plus_one_counter_on(Objects::This)).with_text("Whenever this creature blocks, put a +1/+1 counter on it."))
.with_ability(Ability::activated(vec![Cost::RemoveCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: 1,
            }], vec![], Effect::restrict(Objects::This, Restriction::CantBeBlocked)).with_text("Remove a +1/+1 counter from this creature: This creature can't be blocked this turn."))
}
