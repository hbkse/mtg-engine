use crate::helpers::*;
use crate::ids::WORKHORSE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Workhorse: This creature enters with four +1/+1 counters on it.
// Remove a +1/+1 counter from this creature: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WORKHORSE, "Workhorse", "{6}", &["Horse"], 0, 0)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(4),
            condition: None,
        }))
        .with_ability(mana_ability(
            vec![remove_plus_one_counter()],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless])),
        ))
}
