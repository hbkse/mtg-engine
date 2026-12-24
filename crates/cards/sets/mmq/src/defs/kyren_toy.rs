use crate::helpers::*;
use crate::ids::KYREN_TOY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;

// Kyren Toy: {1}, {T}: Put a charge counter on this artifact.
// {T}, Remove X charge counters from this artifact: Add an amount of {C} equal to X plus one.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KYREN_TOY, "Kyren Toy", "{3}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("{1}, {T}: Put a charge counter on this artifact."),
        )
        // Rules 107.3a / 605.3b: X is announced as the mana ability is activated.
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::RemoveXCounters(named("charge"))],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![ManaType::Colorless],
                count: Amount::Plus(Box::new(Amount::X), 1),
            }),
        ))
}
