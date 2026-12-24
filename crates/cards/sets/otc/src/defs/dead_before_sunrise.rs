use crate::helpers::*;
use crate::ids::DEAD_BEFORE_SUNRISE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Dead Before Sunrise: Until end of turn, outlaw creatures you control get +1/+0 and gain "{T}: This creature deals damage equal to its power to target creature." (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
pub fn card() -> CardDefinition {
    // Rule 611.2c: the creatures on the battlefield as it resolves.
    let outlaws = || Objects::Matching(creatures_you_control().with(outlaw()));
    CardDefinition::instant(DEAD_BEFORE_SUNRISE, "Dead Before Sunrise", "{3}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::pump(outlaws(), 1, 0),
            Effect::gain_ability(
                outlaws(),
                Ability::activated(
                    vec![Cost::Tap],
                    vec![TargetSpec::creature()],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                    },
                )
                .with_text(
                    "{T}: This creature deals damage equal to its power to target creature.",
                ),
            ),
        ]),
    )
}
