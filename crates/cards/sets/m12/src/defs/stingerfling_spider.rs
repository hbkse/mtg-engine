use crate::ids::STINGERFLING_SPIDER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stingerfling Spider: Reach
// When this creature enters, you may destroy target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STINGERFLING_SPIDER,
        "Stingerfling Spider",
        "{4}{G}",
        &["Spider"],
        2,
        5,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Flying),
            )],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may destroy target creature with flying."),
    )
}
