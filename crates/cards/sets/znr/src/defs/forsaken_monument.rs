use crate::helpers::*;
use crate::ids::FORSAKEN_MONUMENT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Forsaken Monument: Colorless creatures you control get +2/+2.
// Whenever you tap a permanent for {C}, add an additional {C}.
// Whenever you cast a colorless spell, you gain 2 life.
pub fn card() -> CardDefinition {
    // Rule 105.2c: a colorless object has no color.
    let colorless = || {
        Predicate::Not(Box::new(Predicate::Color(vec![
            Color::White,
            Color::Blue,
            Color::Black,
            Color::Red,
            Color::Green,
        ])))
    };
    CardDefinition::artifact(FORSAKEN_MONUMENT, "Forsaken Monument", "{5}")
        .legendary()
        .with_ability(Ability::anthem(
            creatures_you_control().with(colorless()),
            2,
            2,
        ))
        .with_ability(
            // Rules 106.12a / 605.1b: a triggered mana ability.
            Ability::triggered(
                Trigger::TappedForManaOfType {
                    what: ObjectFilter::permanent().you_control(),
                    mana: ManaType::Colorless,
                },
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless])),
            )
            .with_text("Whenever you tap a permanent for {C}, add an additional {C}."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().with(colorless())),
                vec![],
                Effect::gain_life(2),
            )
            .with_text("Whenever you cast a colorless spell, you gain 2 life."),
        )
}
