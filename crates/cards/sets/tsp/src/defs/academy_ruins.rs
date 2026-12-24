use crate::helpers::*;
use crate::ids::ACADEMY_RUINS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Academy Ruins: {T}: Add {C}.
// {1}{U}, {T}: Put target artifact card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::land(ACADEMY_RUINS, "Academy Ruins")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Artifact),
                )],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                },
            )
            .with_text(
                "{1}{U}, {T}: Put target artifact card from your graveyard on top of your library.",
            ),
        )
}
