use crate::helpers::*;
use crate::ids::COURT_STREET_DENIZEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Court Street Denizen: Whenever another white creature you control enters, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COURT_STREET_DENIZEN,
        "Court Street Denizen",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().color(Color::White).other()),
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Whenever another white creature you control enters, tap target creature an opponent controls."),
    )
}
