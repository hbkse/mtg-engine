use crate::ids::NEKRATAAL;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nekrataal: First strike
// When this creature enters, destroy target nonartifact, nonblack creature. That creature can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEKRATAAL,
        "Nekrataal",
        "{2}{B}{B}",
        &["Human", "Assassin"],
        2,
        1,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .not_type(Artifact)
                    .not_color(Color::Black),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target nonartifact, nonblack creature. That creature can't be regenerated."),
    )
}
