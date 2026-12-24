use crate::ids::TAUNTING_ARBORMAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Taunting Arbormage: Kicker {3}
// When this creature enters, if it was kicked, all creatures able to block target creature this turn do so.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAUNTING_ARBORMAGE,
        "Taunting Arbormage",
        "{2}{G}",
        &["Elf", "Wizard"],
        2,
        3,
    )
    .with_ability(Ability::kicker("{3}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::creature()],
            Effect::must_block(
                Objects::Matching(ObjectFilter::creature()),
                Objects::Target(0),
            ),
        )
        .with_text("When this creature enters, if it was kicked, all creatures able to block target creature this turn do so."),
    )
}
