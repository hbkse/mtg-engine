use crate::helpers::*;
use crate::ids::HARBIN_VANGUARD_AVIATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Harbin, Vanguard Aviator: Flying
// Whenever you attack with five or more Soldiers, creatures you control get +1/+1 and gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARBIN_VANGUARD_AVIATOR,
        "Harbin, Vanguard Aviator",
        "{W}{U}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::attacked(Who::You).with(EventPredicate::ObjectsAtLeast {
                    filter: ObjectFilter::creature().subtype("Soldier"),
                    n: 5,
                }),
            ),
            vec![],
            Effect::seq(vec![
                pump_team(1, 1),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Flying),
            ]),
        )
        .with_text("Whenever you attack with five or more Soldiers, creatures you control get +1/+1 and gain flying until end of turn."),
    )
}
