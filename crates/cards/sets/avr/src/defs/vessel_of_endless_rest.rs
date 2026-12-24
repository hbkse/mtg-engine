use crate::helpers::*;
use crate::ids::VESSEL_OF_ENDLESS_REST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vessel of Endless Rest: When this artifact enters, put target card from a graveyard on the bottom of its owner's library.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VESSEL_OF_ENDLESS_REST, "Vessel of Endless Rest", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard().for_any_player())],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Bottom,
                },
            )
            .with_text("When this artifact enters, put target card from a graveyard on the bottom of its owner's library."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
