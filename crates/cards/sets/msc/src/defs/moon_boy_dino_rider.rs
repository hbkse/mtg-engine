use crate::helpers::*;
use crate::ids::MOON_BOY_DINO_RIDER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Moon-Boy, Dino Rider: Dinosaur spells you cast cost {1} less to cast.
// Whenever Moon-Boy attacks while you control a Dinosaur, Moon-Boy gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOON_BOY_DINO_RIDER, "Moon-Boy, Dino Rider", "{1}{G}", &["Ape", "Human"], 2, 2)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().subtype("Dinosaur"),
            amount: 1,
            per: None,
        }))
        .with_ability(
            Ability::triggered(
                // Rule 603.2: "attacks while ..." is part of the trigger
                // event, checked only as he attacks.
                Trigger::While {
                    trigger: Box::new(Trigger::this_attacks()),
                    condition: you_control_one(ObjectFilter::permanent().subtype("Dinosaur")),
                },
                vec![],
                Effect::pump_self(1, 1),
            )
            .with_text("Whenever Moon-Boy attacks while you control a Dinosaur, Moon-Boy gets +1/+1 until end of turn."),
        )
}
