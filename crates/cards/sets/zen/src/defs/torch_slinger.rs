use crate::ids::TORCH_SLINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Torch Slinger: Kicker {1}{R} (You may pay an additional {1}{R} as you cast this spell.)
// When this creature enters, if it was kicked, it deals 2 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TORCH_SLINGER,
        "Torch Slinger",
        "{2}{R}",
        &["Goblin", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::kicker("{1}{R}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::creature()],
            Effect::damage(2, 0),
        )
        .with_text(
            "When this creature enters, if it was kicked, it deals 2 damage to target creature.",
        ),
    )
}
