use crate::helpers::*;
use crate::ids::TALE_OF_KATARA_AND_TOPH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Tale of Katara and Toph: Creatures you control have "Whenever this creature becomes tapped for the first time during each of your turns, put a +1/+1 counter on it."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TALE_OF_KATARA_AND_TOPH, "Tale of Katara and Toph", "{2}{G}")
        .with_ability(have(
            creatures_you_control(),
            Ability::triggered(
                // "For the first time" counts every time that creature became tapped this
                // turn, before it had this ability too (rule 603.2).
                Trigger::While {
                    trigger: Box::new(Trigger::On(
                        EventFilter::new(EventKind::Tapped)
                            .object(ObjectFilter::attached_self())
                            .with(EventPredicate::NthAboutObject(1)),
                    )),
                    condition: Condition::YourTurn,
                },
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text("Whenever this creature becomes tapped for the first time during each of your turns, put a +1/+1 counter on it."),
        ))
}
