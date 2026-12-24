use crate::ids::DEATHS_SHADOW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Death's Shadow: This creature gets -X/-X, where X is your life total.
pub fn card() -> CardDefinition {
    // Ruling: a negative life total counts as 0 for X.
    let x = || Amount::IfElse {
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::LifeOf(PlayerRef::Controller),
            n: 1,
        }),
        then: Box::new(Amount::LifeOf(PlayerRef::Controller)),
        otherwise: Box::new(Amount::Fixed(0)),
    };
    let minus_life = || Amount::Scaled(Box::new(x()), -1);
    CardDefinition::creature(DEATHS_SHADOW, "Death's Shadow", "{B}", &["Avatar"], 13, 13)
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: minus_life(),
            toughness: minus_life(),
        }))
}
