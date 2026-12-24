use crate::helpers::*;
use crate::ids::CLEAVING_SKYRIDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cleaving Skyrider: Flash
// Kicker {2}{R} (You may pay an additional {2}{R} as you cast this spell.)
// Flying
// When this creature enters, if it was kicked, it deals X damage to any target, where X is the number of attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLEAVING_SKYRIDER,
        "Cleaving Skyrider",
        "{2}{W}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::kicker("{2}{R}"))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::creature().attacking()),
            },
        )
        .with_text("When this creature enters, if it was kicked, it deals X damage to any target, where X is the number of attacking creatures."),
    )
}
