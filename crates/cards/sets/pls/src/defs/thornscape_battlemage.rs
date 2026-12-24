use crate::ids::THORNSCAPE_BATTLEMAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thornscape Battlemage: Kicker {R} and/or {W} (You may pay an additional {R} and/or {W} as you cast this spell.)
// When this creature enters, if it was kicked with its {R} kicker, it deals 2 damage to any target.
// When this creature enters, if it was kicked with its {W} kicker, destroy target artifact.
// Rule 702.33f: each "kicked with its [A] kicker" ability is linked to that kicker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORNSCAPE_BATTLEMAGE,
        "Thornscape Battlemage",
        "{2}{G}",
        &["Elf", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::kicker("{R}"))
    .with_ability(Ability::kicker("{W}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::KickedWith(0),
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("When this creature enters, if it was kicked with its {R} kicker, it deals 2 damage to any target."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::KickedWith(1),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was kicked with its {W} kicker, destroy target artifact."),
    )
}
