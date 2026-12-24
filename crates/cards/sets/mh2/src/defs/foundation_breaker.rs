use crate::helpers::*;
use crate::ids::FOUNDATION_BREAKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Foundation Breaker: When this creature enters, you may destroy target artifact or enchantment.
// Evoke {1}{G} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOUNDATION_BREAKER,
        "Foundation Breaker",
        "{3}{G}",
        &["Elemental"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may destroy target artifact or enchantment."),
    )
    .evoke("{1}{G}")
}
