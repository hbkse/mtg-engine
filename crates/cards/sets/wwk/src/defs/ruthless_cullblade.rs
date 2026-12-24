use crate::ids::RUTHLESS_CULLBLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ruthless Cullblade: This creature gets +2/+1 as long as an opponent has 10 or less life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUTHLESS_CULLBLADE,
        "Ruthless Cullblade",
        "{1}{B}",
        &["Vampire", "Warrior"],
        2,
        1,
    )
    .with_ability(Ability::as_long_as(
        Condition::ForAnyPlayer {
            players: PlayerRef::EachOpponent,
            // Life of 10 or less: 11 minus life is at least 1.
            condition: Box::new(Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(Amount::Fixed(11)),
                    Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                ),
                n: 1,
            }),
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(1),
        },
    ))
}
