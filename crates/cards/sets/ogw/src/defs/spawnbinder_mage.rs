use crate::ids::SPAWNBINDER_MAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spawnbinder Mage: Cohort — {T}, Tap an untapped Ally you control: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPAWNBINDER_MAGE,
        "Spawnbinder Mage",
        "{3}{W}",
        &["Human", "Wizard", "Ally"],
        2,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::tap_matching(
                    ObjectFilter::creature()
                        .subtype("Ally")
                        .you_control()
                        .tapped(false)
                        .other(),
                    1,
                ),
            ],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Cohort — {T}, Tap an untapped Ally you control: Tap target creature."),
    )
}
