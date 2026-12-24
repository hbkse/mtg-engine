use crate::ids::DRAG_TO_THE_UNDERWORLD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Drag to the Underworld: This spell costs {X} less to cast, where X is your devotion to black.
// Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        DRAG_TO_THE_UNDERWORLD,
        "Drag to the Underworld",
        "{2}{B}{B}",
    )
    .with_ability(Ability::CostsLessBy(Amount::Devotion(vec![Color::Black])))
    .spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}
