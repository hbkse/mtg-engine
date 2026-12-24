use crate::ids::SERPENT_ASSASSIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Serpent Assassin: When this creature enters, you may destroy target nonblack creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERPENT_ASSASSIN,
        "Serpent Assassin",
        "{3}{B}{B}",
        &["Snake", "Assassin"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may destroy target nonblack creature."),
    )
}
