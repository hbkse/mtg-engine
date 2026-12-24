use crate::ids::PHYREXIAN_UNLIFE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Phyrexian Unlife: You don't lose the game for having 0 or less life.
// As long as you have 0 or less life, all damage is dealt to you as though its source had infect. (Damage is dealt to you in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PHYREXIAN_UNLIFE, "Phyrexian Unlife", "{2}{W}")
        // Rule 104.3b doesn't apply to its controller.
        .with_ability(Ability::Static(StaticAbility::NoLossForZeroLife))
        // Rules 702.90b / 120.3b.
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::LifeOf(PlayerRef::Controller),
                n: 1,
            })),
            StaticAbility::DamageDealtAsThoughSourceHad {
                keyword: Keyword::Infect,
                from: None,
                to: Some(Who::You),
            },
        ))
}
