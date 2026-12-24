use crate::helpers::*;
use crate::ids::SHARD_PHOENIX;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Shard Phoenix: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Sacrifice this creature: It deals 2 damage to each creature without flying.
// {R}{R}{R}: Return this card from your graveyard to your hand. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHARD_PHOENIX,
        "Shard Phoenix",
        "{4}{R}",
        &["Phoenix"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().without_keyword(Flying)),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Sacrifice this creature: It deals 2 damage to each creature without flying."),
    )
    // Rule 113.6: the ability works from the graveyard.
    .with_ability(graveyard_ability(
        vec![mana("{R}{R}{R}")],
        Effect::ReturnToHand(Objects::This),
        Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::DuringStep(Step::Upkeep),
        ])),
        "{R}{R}{R}: Return this card from your graveyard to your hand. Activate only during your upkeep.",
    ))
}
