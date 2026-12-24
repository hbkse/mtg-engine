use crate::helpers::*;
use crate::ids::VOLRATHS_STRONGHOLD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Volrath's Stronghold: {T}: Add {C}.
// {1}{B}, {T}: Put target creature card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::land(VOLRATHS_STRONGHOLD, "Volrath's Stronghold")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}"), Cost::Tap],
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                },
            )
            .with_text(
                "{1}{B}, {T}: Put target creature card from your graveyard on top of your library.",
            ),
        )
}
