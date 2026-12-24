use crate::helpers::*;
use crate::ids::WINDSWIFT_SLICE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Windswift Slice: Target creature you control deals damage equal to its power to target creature you don't control. Create a number of 1/1 green Elf Warrior creature tokens equal to the amount of excess damage dealt this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WINDSWIFT_SLICE, "Windswift Slice", "{2}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature().opponent_controls(),
        ],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::Target(0),
                to: DamageTo::Target(1),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            }
            .named("damaged"),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("ltc", token_ids::ELF_WARRIOR_1_1_GREEN),
                Amount::excess_named("damaged"),
            ),
        ]),
    )
}
