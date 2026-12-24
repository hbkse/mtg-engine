use crate::ids::SOMNOMANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Somnomancer: When this creature enters, you may tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOMNOMANCER,
        "Somnomancer",
        "{1}{W/U}",
        &["Kithkin", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::Tap(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may tap target creature."),
    )
}
