use crate::ids::KRAUL_WHIPCRACKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kraul Whipcracker: Reach
// When this creature enters, destroy target token an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRAUL_WHIPCRACKER,
        "Kraul Whipcracker",
        "{B}{G}",
        &["Insect", "Assassin"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().opponent_controls().token(true),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target token an opponent controls."),
    )
}
