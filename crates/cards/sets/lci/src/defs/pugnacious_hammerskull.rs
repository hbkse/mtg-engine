use crate::helpers::*;
use crate::ids::PUGNACIOUS_HAMMERSKULL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Pugnacious Hammerskull: Whenever this creature attacks while you don't control another Dinosaur, put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PUGNACIOUS_HAMMERSKULL,
        "Pugnacious Hammerskull",
        "{2}{G}",
        &["Dinosaur"],
        6,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::this_attacks()),
                condition: Condition::Not(Box::new(you_control_one(
                    ObjectFilter::permanent()
                        .subtype("Dinosaur")
                        .you_control()
                        .other(),
                ))),
            },
            vec![],
            put_counters(Objects::This, stun(), 1),
        )
        .with_text("Whenever this creature attacks while you don't control another Dinosaur, put a stun counter on it."),
    )
}
