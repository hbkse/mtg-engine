use crate::helpers::*;
use crate::ids::PAIRED_TACTICIAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Paired Tactician: Whenever this creature and at least one other Warrior attack, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PAIRED_TACTICIAN,
        "Paired Tactician",
        "{2}{W}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::this_attacks()),
                condition: control_at_least(
                    ObjectFilter::creature().subtype("Warrior").attacking().other(),
                    1,
                ),
            },
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("Whenever this creature and at least one other Warrior attack, put a +1/+1 counter on this creature."),
    )
}
