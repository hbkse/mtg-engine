use crate::helpers::*;
use crate::ids::MOONRING_ISLAND;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Moonring Island: ({T}: Add {U}.)
// This land enters tapped.
// {U}, {T}: Look at the top card of target player's library. Activate only if you control two or more blue permanents.
pub fn card() -> CardDefinition {
    CardDefinition::land(MOONRING_ISLAND, "Moonring Island")
        .with_subtypes(&["Island"])
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(control_at_least(
                    ObjectFilter::permanent().color(Color::Blue),
                    2,
                )),
                ..ActivatedAbility::new(
                    vec![mana("{U}"), Cost::Tap],
                    vec![TargetSpec::player()],
                    Effect::LookAt {
                        what: Objects::TopOfLibrary {
                            of: PlayerRef::Target(0),
                            count: Box::new(Amount::Fixed(1)),
                        },
                        player: PlayerRef::Controller,
                    },
                )
            })
            .with_text("{U}, {T}: Look at the top card of target player's library. Activate only if you control two or more blue permanents."),
        )
}
