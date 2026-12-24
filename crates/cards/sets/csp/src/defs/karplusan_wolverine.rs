use crate::ids::KARPLUSAN_WOLVERINE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Karplusan Wolverine: Whenever this creature becomes blocked, you may have it deal 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARPLUSAN_WOLVERINE,
        "Karplusan Wolverine",
        "{R}",
        &["Wolverine", "Beast"],
        1,
        1,
    )
    .with_supertype(Supertype::Snow)
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![TargetSpec::any_target()],
            Effect::Optional {
                effect: Box::new(Effect::damage(1, 0)),
            },
        )
        .with_text(
            "Whenever this creature becomes blocked, you may have it deal 1 damage to any target.",
        ),
    )
}
