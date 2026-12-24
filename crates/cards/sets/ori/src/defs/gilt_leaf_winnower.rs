use crate::ids::GILT_LEAF_WINNOWER;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gilt-Leaf Winnower: Menace (This creature can't be blocked except by two or more creatures.)
// When this creature enters, you may destroy target non-Elf creature whose power and toughness aren't equal.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GILT_LEAF_WINNOWER,
        "Gilt-Leaf Winnower",
        "{3}{B}{B}",
        &["Elf", "Warrior"],
        4,
        3,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            // Rule 208.1: power and toughness compared as they are now.
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .not_subtype("Elf")
                    .power_equals_toughness(false),
            )],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may destroy target non-Elf creature whose power and toughness aren't equal."),
    )
}
