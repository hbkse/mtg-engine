use crate::helpers::*;
use crate::ids::LEMBAS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};

// Lembas: When this artifact enters, scry 1, then draw a card.
// {2}, {T}, Sacrifice this artifact: You gain 3 life.
// When this artifact is put into a graveyard from the battlefield, its owner shuffles it into their library.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LEMBAS, "Lembas", "{2}")
        .with_subtypes(&["Food"])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![Effect::scry(1), Effect::draw(1)]))
                .with_text("When this artifact enters, scry 1, then draw a card."),
        )
        .with_ability(food_ability("artifact"))
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::PutIntoLibrary {
                    what: Objects::Triggering,
                    position: LibraryPosition::Shuffled,
                },
            )
            .with_text("When this artifact is put into a graveyard from the battlefield, its owner shuffles it into their library."),
        )
}
