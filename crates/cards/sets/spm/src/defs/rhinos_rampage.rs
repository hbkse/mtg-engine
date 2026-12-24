use crate::helpers::*;
use crate::ids::RHINOS_RAMPAGE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rhino's Rampage: Target creature you control gets +1/+0 until end of turn. It fights target creature an opponent controls. When excess damage is dealt to the creature an opponent controls this way, destroy up to one target noncreature artifact with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RHINOS_RAMPAGE, "Rhino's Rampage", "{R/G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            // The fight records the excess damage dealt to its second
            // creature (rule 120.4b).
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            }
            .named("damaged"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::excess_named("damaged"),
                    n: 1,
                },
                Effect::ReflexiveTrigger {
                    targets: vec![
                        TargetSpec::object(
                            ObjectFilter::permanent()
                                .with_type(CardType::Artifact)
                                .not_type(CardType::Creature)
                                .max_mana_value(3),
                        )
                        .optional(),
                    ],
                    effect: Box::new(Effect::Destroy(Objects::Target(0))),
                },
            ),
        ]),
    )
}
