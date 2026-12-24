use crate::ids::RANK_AND_FILE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Rank and File: When this creature enters, green creatures get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RANK_AND_FILE,
        "Rank and File",
        "{2}{B}{B}",
        &["Zombie"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::pump(
                Objects::Matching(ObjectFilter::creature().color(Color::Green)),
                -1,
                -1,
            ),
        )
        .with_text("When this creature enters, green creatures get -1/-1 until end of turn."),
    )
}
