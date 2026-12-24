use crate::ids::VALLEY_QUESTCALLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Valley Questcaller: Whenever one or more other Rabbits, Bats, Birds, and/or Mice you control enter, scry 1.
// Other Rabbits, Bats, Birds, and Mice you control get +1/+1.
pub fn card() -> CardDefinition {
    let others = || {
        ObjectFilter::permanent()
            .you_control()
            .other()
            .subtype("Rabbit")
            .subtype("Bat")
            .subtype("Bird")
            .subtype("Mouse")
    };
    CardDefinition::creature(
        VALLEY_QUESTCALLER,
        "Valley Questcaller",
        "{1}{W}",
        &["Rabbit", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::new(EventKind::Entered).object(others())),
            vec![],
            Effect::scry(1),
        )
        .with_text("Whenever one or more other Rabbits, Bats, Birds, and/or Mice you control enter, scry 1."),
    )
    .with_ability(Ability::anthem(others(), 1, 1))
}
