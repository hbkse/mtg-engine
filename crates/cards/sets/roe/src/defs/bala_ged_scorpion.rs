use crate::ids::BALA_GED_SCORPION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bala Ged Scorpion: When this creature enters, you may destroy target creature with power 1 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALA_GED_SCORPION,
        "Bala Ged Scorpion",
        "{3}{B}",
        &["Scorpion"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().max_power(1))],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text(
            "When this creature enters, you may destroy target creature with power 1 or less.",
        ),
    )
}
