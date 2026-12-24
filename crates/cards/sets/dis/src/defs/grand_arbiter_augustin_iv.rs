use crate::ids::GRAND_ARBITER_AUGUSTIN_IV;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Grand Arbiter Augustin IV: White spells you cast cost {1} less to cast.
// Blue spells you cast cost {1} less to cast.
// Spells your opponents cast cost {1} more to cast.
pub fn card() -> CardDefinition {
    let reduction = |color: Color| {
        Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().color(color).you_control(),
            amount: 1,
            per: None,
        })
    };
    CardDefinition::creature(
        GRAND_ARBITER_AUGUSTIN_IV,
        "Grand Arbiter Augustin IV",
        "{2}{W}{U}",
        &["Human", "Advisor"],
        2,
        3,
    )
    .legendary()
    .with_ability(reduction(Color::White))
    .with_ability(reduction(Color::Blue))
    .with_ability(Ability::Static(StaticAbility::CostIncrease {
        spells: ObjectFilter::spell().opponent_controls(),
        amount: 1,
    }))
}
