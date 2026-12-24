use crate::helpers::*;
use crate::ids::MARKOV_ENFORCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Markov Enforcer: Whenever this creature or another Vampire you control enters, this creature fights up to one target creature an opponent controls.
// Whenever a creature dealt damage by this creature this turn dies, create a Blood token. (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARKOV_ENFORCER,
        "Markov Enforcer",
        "{4}{R}{R}",
        &["Vampire", "Soldier"],
        6,
        6,
    )
    .with_ability(
        Ability::triggered(
            // Rule 109.2: "another Vampire" is any permanent of that type.
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Vampire").you_control(),
            ])),
            vec![TargetSpec::object(opponents_creature()).optional()],
            Effect::Fight {
                a: Objects::This,
                b: Objects::Target(0),
            },
        )
        .with_text("Whenever this creature or another Vampire you control enters, this creature fights up to one target creature an opponent controls."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().damaged_by_source()),
            vec![],
            create_blood(Amount::Fixed(1)),
        )
        .with_text("Whenever a creature dealt damage by this creature this turn dies, create a Blood token."),
    )
}
