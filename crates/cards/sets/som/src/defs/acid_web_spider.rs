use crate::ids::ACID_WEB_SPIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Acid Web Spider: Reach
// When this creature enters, you may destroy target Equipment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACID_WEB_SPIDER,
        "Acid Web Spider",
        "{3}{G}{G}",
        &["Spider"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Equipment"),
            )],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may destroy target Equipment."),
    )
}
