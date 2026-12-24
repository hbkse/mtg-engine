use crate::helpers::*;
use crate::ids::GOGO_MASTER_OF_MIMICRY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Gogo, Master of Mimicry: {X}{X}, {T}: Copy target activated or triggered ability you control X times. You may choose new targets for the copies. This ability can't be copied and X can't be 0. (Mana abilities can't be targeted.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOGO_MASTER_OF_MIMICRY,
        "Gogo, Master of Mimicry",
        "{2}{U}",
        &["Wizard"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::Activated(ActivatedAbility {
            // Rules 107.3a / 602.2b: "X can't be 0", checked with the X
            // announced.
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::X,
                n: 1,
            }),
            ..ActivatedAbility::new(
                vec![mana("{X}{X}"), Cost::Tap],
                vec![TargetSpec::own_stack_ability(false)],
                // Rules 707.10 / 707.10c: each copy may get new targets.
                Effect::Repeat {
                    times: Amount::X,
                    effect: Box::new(Effect::CopyAbility { target: Objects::Target(0) }),
                },
            )
        })
        .with_text("{X}{X}, {T}: Copy target activated or triggered ability you control X times. You may choose new targets for the copies. This ability can't be copied and X can't be 0.")
        // Rule 113.6g.
        .cant_be_copied(),
    )
}
