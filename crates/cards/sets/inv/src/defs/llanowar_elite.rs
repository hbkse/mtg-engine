use crate::ids::LLANOWAR_ELITE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Llanowar Elite: Kicker {8}
// Trample
// If this creature was kicked, it enters with five +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LLANOWAR_ELITE, "Llanowar Elite", "{G}", &["Elf"], 1, 1)
        .with_ability(Ability::kicker("{8}"))
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: 5.into(),
            condition: Some(Condition::Kicked),
        }))
}
