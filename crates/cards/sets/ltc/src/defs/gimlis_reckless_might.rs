use crate::helpers::*;
use crate::ids::GIMLIS_RECKLESS_MIGHT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Gimli's Reckless Might: Creatures you control have haste.
// Formidable — Whenever you attack, if creatures you control have total power 8 or greater, target attacking creature you control fights up to one target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GIMLIS_RECKLESS_MIGHT, "Gimli's Reckless Might", "{3}{R}")
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Haste))
        .with_ability(
            // Rule 603.4: checked again as it resolves.
            Ability::triggered_if(
                Trigger::attack(Who::You, 1),
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(creatures_you_control()),
                        what: Aggregate::TotalPower,
                    },
                    n: 8,
                },
                vec![
                    TargetSpec::object(creatures_you_control().attacking()),
                    TargetSpec::object(opponents_creature()).optional(),
                ],
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            )
            .with_text("Formidable — Whenever you attack, if creatures you control have total power 8 or greater, target attacking creature you control fights up to one target creature you don't control."),
        )
}
