use crate::helpers::*;
use crate::ids::STEEL_EXEMPLAR;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Steel Exemplar: Trample
// This creature enters with two +1/+1 counters on it unless two or more colors of mana were spent to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STEEL_EXEMPLAR, "Steel Exemplar", "{5}", &["Wizard"], 4, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Trample])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
            condition: Some(Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: colors_spent(),
                n: 2,
            }))),
        }))
}
