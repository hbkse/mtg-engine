use crate::helpers::*;
use crate::ids::CRYPTID_INSPECTOR;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Cryptid Inspector: Vigilance
// Whenever a face-down permanent you control enters and whenever this creature or another permanent you control is turned face up, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRYPTID_INSPECTOR,
        "Cryptid Inspector",
        "{2}{G}",
        &["Elf", "Warrior"],
        2,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::enters(ObjectFilter::permanent().face_down(true).you_control()),
                Trigger::On(
                    EventFilter::new(EventKind::TurnedFaceUp)
                        .object(ObjectFilter::permanent().you_control()),
                ),
            ]),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever a face-down permanent you control enters and whenever this creature or another permanent you control is turned face up, put a +1/+1 counter on this creature."),
    )
}
