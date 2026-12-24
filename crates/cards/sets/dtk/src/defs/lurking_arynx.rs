use crate::helpers::*;
use crate::ids::LURKING_ARYNX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::*;

// Lurking Arynx: Formidable — {2}{G}: Target creature blocks this creature this turn if able. Activate only if creatures you control have total power 8 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LURKING_ARYNX,
        "Lurking Arynx",
        "{4}{G}",
        &["Cat", "Beast"],
        3,
        5,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::TotalPower,
                },
                n: 8,
            }),
            ..ActivatedAbility::new(
                vec![mana("{2}{G}")],
                vec![TargetSpec::creature()],
                Effect::must_block(Objects::Target(0), Objects::This),
            )
        })
        .with_text("Formidable — {2}{G}: Target creature blocks this creature this turn if able. Activate only if creatures you control have total power 8 or greater."),
    )
}
