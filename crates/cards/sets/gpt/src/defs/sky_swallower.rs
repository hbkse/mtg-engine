use crate::ids::SKY_SWALLOWER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sky Swallower: Flying
// When this creature enters, target opponent gains control of all other permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKY_SWALLOWER,
        "Sky Swallower",
        "{3}{U}{U}",
        &["Leviathan"],
        8,
        8,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::GainControl {
                what: Objects::Matching(ObjectFilter::permanent().you_control().other()),
                player: PlayerRef::Target(0),
                until_end_of_turn: false,
            },
        )
        .with_text("When this creature enters, target opponent gains control of all other permanents you control."),
    )
}
