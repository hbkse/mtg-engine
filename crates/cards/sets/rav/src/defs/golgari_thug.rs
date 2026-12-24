use crate::helpers::*;
use crate::ids::GOLGARI_THUG;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Golgari Thug: When this creature dies, put target creature card from your graveyard on top of your library.
// Dredge 4 (If you would draw a card, you may mill four cards instead. If you do, return this card from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOLGARI_THUG, "Golgari Thug", "{1}{B}", &["Human", "Warrior"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                },
            )
            .with_text("When this creature dies, put target creature card from your graveyard on top of your library."),
        )
        .with_ability(Ability::dredge(4))
}
