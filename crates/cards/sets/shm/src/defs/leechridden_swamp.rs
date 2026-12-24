use crate::helpers::*;
use crate::ids::LEECHRIDDEN_SWAMP;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Leechridden Swamp: ({T}: Add {B}.)
// This land enters tapped.
// {B}, {T}: Each opponent loses 1 life. Activate only if you control two or more black permanents.
pub fn card() -> CardDefinition {
    CardDefinition::land(LEECHRIDDEN_SWAMP, "Leechridden Swamp")
        .with_subtypes(&["Swamp"])
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(control_at_least(
                    ObjectFilter::permanent().color(Color::Black),
                    2,
                )),
                ..ActivatedAbility::new(
                    vec![mana("{B}"), Cost::Tap],
                    vec![],
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: Amount::Fixed(1),
                    },
                )
            })
            .with_text("{B}, {T}: Each opponent loses 1 life. Activate only if you control two or more black permanents."),
        )
}
