use crate::helpers::*;
use crate::ids::MOSSDOG;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Mossdog: Whenever this creature becomes the target of a spell or ability an opponent controls, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOSSDOG, "Mossdog", "{G}", &["Plant", "Dog"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Opponent),
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("Whenever this creature becomes the target of a spell or ability an opponent controls, put a +1/+1 counter on this creature."),
    )
}
