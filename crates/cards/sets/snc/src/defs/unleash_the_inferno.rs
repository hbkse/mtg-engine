use crate::helpers::*;
use crate::ids::UNLEASH_THE_INFERNO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Unleash the Inferno: Unleash the Inferno deals 7 damage to target creature or planeswalker. When it deals excess damage this way, destroy target artifact or enchantment an opponent controls with mana value less than or equal to that amount of excess damage.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNLEASH_THE_INFERNO, "Unleash the Inferno", "{1}{B}{R}{G}").spell(
        vec![TargetSpec::object(creature_or_planeswalker())],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(7),
            }
            .named("damaged"),
            // Rule 120.4b: the excess damage this dealt.
            Effect::SetX(Amount::excess_named("damaged")),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::excess_named("damaged"),
                    n: 1,
                },
                Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        artifact_or_enchantment()
                            .opponent_controls()
                            .max_mana_value_amount(Amount::X),
                    )],
                    effect: Box::new(Effect::Destroy(Objects::Target(0))),
                },
            ),
        ]),
    )
}
