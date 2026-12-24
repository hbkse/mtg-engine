use crate::helpers::{another_ally_enters, plus_one_counter_on};
use crate::ids::EARTH_KINGS_LIEUTENANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Earth King's Lieutenant: Trample
// When this creature enters, put a +1/+1 counter on each other Ally creature you control.
// Whenever another Ally you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARTH_KINGS_LIEUTENANT,
        "Earth King's Lieutenant",
        "{G}{W}",
        &["Human", "Soldier", "Ally"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            plus_one_counter_on(Objects::Matching(
                ObjectFilter::creature().subtype("Ally").you_control().other(),
            )),
        )
        .with_text("When this creature enters, put a +1/+1 counter on each other Ally creature you control."),
    )
    .with_ability(
        Ability::triggered(another_ally_enters(), vec![], plus_one_counter_on(Objects::This))
            .with_text("Whenever another Ally you control enters, put a +1/+1 counter on this creature."),
    )
}
