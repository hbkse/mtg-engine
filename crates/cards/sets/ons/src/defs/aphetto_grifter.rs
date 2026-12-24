use crate::helpers::*;
use crate::ids::APHETTO_GRIFTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aphetto Grifter: Tap two untapped Wizards you control: Tap target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APHETTO_GRIFTER,
        "Aphetto Grifter",
        "{2}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(of_type("Wizard").you_control(), 2)],
            vec![TargetSpec::permanent()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Tap two untapped Wizards you control: Tap target permanent."),
    )
}
