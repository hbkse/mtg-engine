use crate::ids::AETHERSQUALL_ANCIENT;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Aethersquall Ancient: Flying
// At the beginning of your upkeep, you get {E}{E}{E} (three energy counters).
// Pay eight {E}: Return all other creatures to their owners' hands. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHERSQUALL_ANCIENT,
        "Aethersquall Ancient",
        "{5}{U}{U}",
        &["Leviathan"],
        6,
        6,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::energy(PlayerRef::Controller, 3),
        )
        .with_text("At the beginning of your upkeep, you get {E}{E}{E} (three energy counters)."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![Cost::PayEnergy(8)],
                vec![],
                Effect::ReturnToHand(Objects::Matching(ObjectFilter::creature().other())),
            )
        })
        .with_text("Pay eight {E}: Return all other creatures to their owners' hands. Activate only as a sorcery."),
    )
}
