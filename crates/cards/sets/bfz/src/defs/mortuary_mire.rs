use crate::helpers::*;
use crate::ids::MORTUARY_MIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::ManaType::Black;
use mtg_engine_core::target::TargetSpec;

// Mortuary Mire: This land enters tapped.
// When this land enters, you may put target creature card from your graveyard on top of your library.
// {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(MORTUARY_MIRE, "Mortuary Mire")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::Optional {
                    effect: Box::new(Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        position: LibraryPosition::Top,
                    }),
                },
            )
            .with_text("When this land enters, you may put target creature card from your graveyard on top of your library."),
        )
        .with_ability(Ability::tap_for_mana(Black))
}
