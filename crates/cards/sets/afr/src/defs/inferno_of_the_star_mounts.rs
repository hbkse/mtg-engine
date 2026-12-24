use crate::helpers::mana;
use crate::ids::INFERNO_OF_THE_STAR_MOUNTS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Inferno of the Star Mounts: This spell can't be countered.
// Flying, haste
// {R}: Inferno of the Star Mounts gets +1/+0 until end of turn. When its power becomes 20 this way, it deals 20 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INFERNO_OF_THE_STAR_MOUNTS,
        "Inferno of the Star Mounts",
        "{4}{R}{R}",
        &["Dragon"],
        6,
        6,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                Effect::when(
                    Condition::All(vec![
                        Condition::AmountAtLeast {
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Power,
                            },
                            n: 20,
                        },
                        Condition::Not(Box::new(Condition::AmountAtLeast {
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Power,
                            },
                            n: 21,
                        })),
                    ]),
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::any_target()],
                        effect: Box::new(Effect::damage(20, 0)),
                    },
                ),
            ]),
        )
        .with_text("{R}: Inferno of the Star Mounts gets +1/+0 until end of turn. When its power becomes 20 this way, it deals 20 damage to any target."),
    )
}
