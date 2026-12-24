use crate::ids::FAIRGROUNDS_WARDEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fairgrounds Warden: When this creature enters, exile target creature an opponent controls until this creature leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAIRGROUNDS_WARDEN,
        "Fairgrounds Warden",
        "{2}{W}",
        &["Dwarf", "Soldier"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this creature enters, exile target creature an opponent controls until this creature leaves the battlefield."),
    )
}
