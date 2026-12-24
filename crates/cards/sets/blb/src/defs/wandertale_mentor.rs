use crate::helpers::*;
use crate::ids::WANDERTALE_MENTOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::object::CounterKind;

// Wandertale Mentor: Whenever you expend 4, put a +1/+1 counter on this creature. (You expend 4 as you spend your fourth total mana to cast spells during a turn.)
// {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WANDERTALE_MENTOR,
        "Wandertale Mentor",
        "{R}{G}",
        &["Raccoon", "Bard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::expend(Who::You, 4),
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("Whenever you expend 4, put a +1/+1 counter on this creature."),
    )
    .with_ability(Ability::tap_for_mana_of_choice(&[Red, Green]))
}
