use crate::ids::DIVINITY_OF_PRIDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Divinity of Pride: Flying, lifelink
// This creature gets +4/+4 as long as you have 25 or more life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIVINITY_OF_PRIDE,
        "Divinity of Pride",
        "{W/B}{W/B}{W/B}{W/B}{W/B}",
        &["Spirit", "Avatar"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::LifeOf(PlayerRef::Controller),
            n: 25,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(4),
            toughness: Amount::Fixed(4),
        },
    ))
}
