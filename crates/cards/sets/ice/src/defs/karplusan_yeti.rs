use crate::ids::KARPLUSAN_YETI;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Karplusan Yeti: {T}: This creature deals damage equal to its power to target creature. That creature deals damage equal to its power to this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARPLUSAN_YETI,
        "Karplusan Yeti",
        "{3}{R}{R}",
        &["Yeti"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            // Two instructions, one after the other (rule 608.2c), each
            // creature the source of its own damage.
            Effect::seq(vec![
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
            ]),
        )
        .with_text("{T}: This creature deals damage equal to its power to target creature. That creature deals damage equal to its power to this creature."),
    )
}
