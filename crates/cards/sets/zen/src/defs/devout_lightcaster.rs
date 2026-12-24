use crate::ids::DEVOUT_LIGHTCASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Devout Lightcaster: Protection from black
// When this creature enters, exile target black permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVOUT_LIGHTCASTER,
        "Devout Lightcaster",
        "{W}{W}{W}",
        &["Kor", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().color(Color::Black),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("When this creature enters, exile target black permanent."),
    )
}
