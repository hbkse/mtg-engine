use crate::helpers::*;
use crate::ids::MADBLIND_MOUNTAIN;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Madblind Mountain: ({T}: Add {R}.)
// This land enters tapped.
// {R}, {T}: Shuffle your library. Activate only if you control two or more red permanents.
pub fn card() -> CardDefinition {
    CardDefinition::land(MADBLIND_MOUNTAIN, "Madblind Mountain")
        .with_subtypes(&["Mountain"])
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(control_at_least(
                    ObjectFilter::permanent().color(Color::Red),
                    2,
                )),
                ..ActivatedAbility::new(
                    vec![mana("{R}"), Cost::Tap],
                    vec![],
                    Effect::Shuffle {
                        player: PlayerRef::Controller,
                    },
                )
            })
            .with_text("{R}, {T}: Shuffle your library. Activate only if you control two or more red permanents."),
        )
}
