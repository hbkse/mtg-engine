use crate::helpers::*;
use crate::ids::STEEL_WRECKING_BALL;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Steel Wrecking Ball: When this artifact enters, it deals 5 damage to target creature.
// {1}{R}, Discard this card: Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STEEL_WRECKING_BALL, "Steel Wrecking Ball", "{5}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(5),
                },
            )
            .with_text("When this artifact enters, it deals 5 damage to target creature."),
        )
        .with_ability(
            // Rule 113.6j: the discard cost makes it work from the hand.
            Ability::activated(
                vec![mana("{1}{R}"), Cost::DiscardThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{1}{R}, Discard this card: Destroy target artifact."),
        )
}
