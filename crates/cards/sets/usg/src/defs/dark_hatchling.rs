use crate::ids::DARK_HATCHLING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dark Hatchling: Flying
// When this creature enters, destroy target nonblack creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARK_HATCHLING,
        "Dark Hatchling",
        "{4}{B}{B}",
        &["Horror"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, destroy target nonblack creature. It can't be regenerated.",
        ),
    )
}
