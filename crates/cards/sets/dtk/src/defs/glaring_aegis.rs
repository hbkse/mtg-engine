use crate::helpers::*;
use crate::ids::GLARING_AEGIS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Glaring Aegis: Enchant creature
// When this Aura enters, tap target creature an opponent controls.
// Enchanted creature gets +1/+3.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GLARING_AEGIS,
        "Glaring Aegis",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creatures())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("When this Aura enters, tap target creature an opponent controls."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 3))
}
