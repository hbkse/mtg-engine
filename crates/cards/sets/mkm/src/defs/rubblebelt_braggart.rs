use crate::ids::RUBBLEBELT_BRAGGART;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rubblebelt Braggart: Whenever this creature attacks, if it's not suspected, you may suspect it. (A suspected creature has menace and can't block.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUBBLEBELT_BRAGGART,
        "Rubblebelt Braggart",
        "{4}{R}",
        &["Lizard", "Warrior"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature().suspected(true),
            })),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::suspect(Objects::This)),
            },
        )
        .with_text("Whenever this creature attacks, if it's not suspected, you may suspect it. (A suspected creature has menace and can't block.)"),
    )
}
