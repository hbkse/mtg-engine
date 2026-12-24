use crate::helpers::*;
use crate::ids::KARSTODERM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Karstoderm: This creature enters with five +1/+1 counters on it.
// Whenever an artifact enters, remove a +1/+1 counter from this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KARSTODERM, "Karstoderm", "{2}{G}{G}", &["Beast"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(5),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::enters(artifact()),
                vec![],
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever an artifact enters, remove a +1/+1 counter from this creature."),
        )
}
