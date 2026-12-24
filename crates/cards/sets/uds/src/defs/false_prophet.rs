use crate::ids::FALSE_PROPHET;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// False Prophet: When this creature dies, exile all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALSE_PROPHET,
        "False Prophet",
        "{2}{W}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::exile(Objects::Matching(ObjectFilter::creature())),
        )
        .with_text("When this creature dies, exile all creatures."),
    )
}
