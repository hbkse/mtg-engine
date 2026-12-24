use crate::helpers::*;
use crate::ids::DRAGON_SCARRED_BEAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dragon-Scarred Bear: Formidable — {1}{G}: Regenerate this creature. Activate only if creatures you control have total power 8 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRAGON_SCARRED_BEAR, "Dragon-Scarred Bear", "{2}{G}", &["Bear"], 3, 2)
    .with_ability(Ability::Activated(ActivatedAbility {
            condition: Some(Condition::AmountAtLeast {
        amount: Amount::Aggregate { over: Objects::Matching(creatures_you_control()), what: Aggregate::TotalPower },
        n: 8,
    }),
            ..ActivatedAbility::new(vec![mana("{1}{G}")], vec![], Effect::regenerate(Objects::This))
        })
        .with_text("Formidable — {1}{G}: Regenerate this creature. Activate only if creatures you control have total power 8 or greater."))
}
