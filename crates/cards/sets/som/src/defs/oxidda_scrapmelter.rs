use crate::ids::OXIDDA_SCRAPMELTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Oxidda Scrapmelter: When this creature enters, destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OXIDDA_SCRAPMELTER,
        "Oxidda Scrapmelter",
        "{3}{R}",
        &["Beast"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target artifact."),
    )
}
