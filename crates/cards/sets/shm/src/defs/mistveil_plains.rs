use crate::helpers::*;
use crate::ids::MISTVEIL_PLAINS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mistveil Plains: ({T}: Add {W}.)
// This land enters tapped.
// {W}, {T}: Put target card from your graveyard on the bottom of your library. Activate only if you control two or more white permanents.
pub fn card() -> CardDefinition {
    CardDefinition::land(MISTVEIL_PLAINS, "Mistveil Plains")
        .with_subtypes(&["Plains"])
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(control_at_least(
                    ObjectFilter::permanent().color(Color::White),
                    2,
                )),
                ..ActivatedAbility::new(
                    vec![mana("{W}"), Cost::Tap],
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard().you_control(),
                    )],
                    Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        position: LibraryPosition::Bottom,
                    },
                )
            })
            .with_text("{W}, {T}: Put target card from your graveyard on the bottom of your library. Activate only if you control two or more white permanents."),
        )
}
