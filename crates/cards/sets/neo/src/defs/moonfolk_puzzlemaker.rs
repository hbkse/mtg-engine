use crate::ids::MOONFOLK_PUZZLEMAKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Moonfolk Puzzlemaker: Flying
// Whenever this creature becomes tapped, scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOONFOLK_PUZZLEMAKER,
        "Moonfolk Puzzlemaker",
        "{2}{U}",
        &["Moonfolk", "Wizard"],
        1,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::scry(1),
        )
        .with_text("Whenever this creature becomes tapped, scry 1."),
    )
}
