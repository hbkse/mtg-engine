use crate::helpers::*;
use crate::ids::SAPSEEP_FOREST;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Sapseep Forest: ({T}: Add {G}.)
// This land enters tapped.
// {G}, {T}: You gain 1 life. Activate only if you control two or more green permanents.
pub fn card() -> CardDefinition {
    CardDefinition::land(SAPSEEP_FOREST, "Sapseep Forest")
        .with_subtypes(&["Forest"])
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(control_at_least(
                    ObjectFilter::permanent().color(Color::Green),
                    2,
                )),
                ..ActivatedAbility::new(
                    vec![mana("{G}"), Cost::Tap],
                    vec![],
                    Effect::gain_life(1),
                )
            })
            .with_text("{G}, {T}: You gain 1 life. Activate only if you control two or more green permanents."),
        )
}
