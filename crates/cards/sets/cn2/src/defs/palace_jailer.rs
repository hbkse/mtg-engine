use crate::helpers::*;
use crate::ids::PALACE_JAILER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;

// Palace Jailer: When this creature enters, you become the monarch.
// When this creature enters, exile target creature an opponent controls until an opponent becomes the monarch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PALACE_JAILER,
        "Palace Jailer",
        "{2}{W}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller)).with_text("When this creature enters, you become the monarch."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::ExileUntilEvent {
                what: Objects::Target(0),
                until: EventFilter::became_monarch(Who::Opponent),
            },
        )
        .with_text("When this creature enters, exile target creature an opponent controls until an opponent becomes the monarch."),
    )
}
