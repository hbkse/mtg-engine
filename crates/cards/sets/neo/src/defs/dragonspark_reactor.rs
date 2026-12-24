use crate::helpers::*;
use crate::ids::DRAGONSPARK_REACTOR;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dragonspark Reactor: Whenever this artifact or another artifact you control enters, put a charge counter on this artifact.
// {4}, Sacrifice this artifact: It deals damage equal to the number of charge counters on it to target player and that much damage to up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DRAGONSPARK_REACTOR, "Dragonspark Reactor", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                ),
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("Whenever this artifact or another artifact you control enters, put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::SacrificeThis],
                vec![TargetSpec::player(), TargetSpec::creature().optional()],
                // Rule 608.2h: the counters it had as it left the battlefield.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Several(vec![DamageTo::Target(0), DamageTo::Target(1)]),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("charge")),
                    },
                },
            )
            .with_text("{4}, Sacrifice this artifact: It deals damage equal to the number of charge counters on it to target player and that much damage to up to one target creature."),
        )
}
