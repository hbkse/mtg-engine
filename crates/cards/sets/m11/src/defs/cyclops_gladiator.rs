use crate::ids::CYCLOPS_GLADIATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Cyclops Gladiator: Whenever this creature attacks, you may have it deal damage equal to its power to target creature defending player controls. If you do, that creature deals damage equal to its power to this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CYCLOPS_GLADIATOR,
        "Cyclops Gladiator",
        "{1}{R}{R}{R}",
        &["Cyclops", "Warrior"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            // Two instructions, each creature the source of its own damage
            // (not a fight, rule 701.14): the Cyclops first, then the target.
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                    },
                    Effect::DealDamage {
                        from: Objects::Target(0),
                        to: DamageTo::Each(ObjectFilter::attached_self()),
                        amount: Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::Power,
                        },
                    },
                ])),
            },
        )
        .with_text("Whenever this creature attacks, you may have it deal damage equal to its power to target creature defending player controls. If you do, that creature deals damage equal to its power to this creature."),
    )
}
