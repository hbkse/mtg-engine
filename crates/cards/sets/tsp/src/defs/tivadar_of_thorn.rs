use crate::ids::TIVADAR_OF_THORN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Tivadar of Thorn: First strike, protection from red
// When Tivadar enters, destroy target Goblin.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIVADAR_OF_THORN,
        "Tivadar of Thorn",
        "{1}{W}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Goblin"),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When Tivadar enters, destroy target Goblin."),
    )
}
