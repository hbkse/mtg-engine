use crate::ids::VOLLEY_VETERAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Volley Veteran: When this creature enters, it deals damage to target creature an opponent controls equal to the number of Goblins you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLLEY_VETERAN,
        "Volley Veteran",
        "{3}{R}",
        &["Goblin", "Warrior"],
        4,
        2,
    )
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::creature().opponent_controls()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent().subtype("Goblin").you_control(),
                ),
                what: Aggregate::Count,
            },
        },
    ).with_text("When this creature enters, it deals damage to target creature an opponent controls equal to the number of Goblins you control."))
}
