use crate::helpers::*;
use crate::ids::ATARKA_BEASTBREAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Atarka Beastbreaker: Formidable — {4}{G}: This creature gets +4/+4 until end of turn. Activate only if creatures you control have total power 8 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ATARKA_BEASTBREAKER, "Atarka Beastbreaker", "{1}{G}", &["Human", "Warrior"], 2, 2)
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::AmountAtLeast {
        amount: Amount::Aggregate { over: Objects::Matching(creatures_you_control()), what: Aggregate::TotalPower },
        n: 8,
    }),
            ..ActivatedAbility::new(vec![mana("{4}{G}")], vec![], Effect::pump_self(4, 4))
        })
        .with_text("Formidable — {4}{G}: This creature gets +4/+4 until end of turn. Activate only if creatures you control have total power 8 or greater."),
    )
}
