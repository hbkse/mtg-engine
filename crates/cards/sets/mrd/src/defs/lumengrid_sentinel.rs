use crate::helpers::*;
use crate::ids::LUMENGRID_SENTINEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Lumengrid Sentinel: Flying
// Whenever an artifact you control enters, you may tap target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUMENGRID_SENTINEL,
        "Lumengrid Sentinel",
        "{2}{U}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(artifact().you_control()),
            vec![TargetSpec::permanent()],
            Effect::Optional {
                effect: Box::new(Effect::Tap(Objects::Target(0))),
            },
        )
        .with_text("Whenever an artifact you control enters, you may tap target permanent."),
    )
}
