use crate::helpers::*;
use crate::ids::BROTHERS_YAMAZAKI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;

// Brothers Yamazaki: Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// If there are exactly two permanents named Brothers Yamazaki on the battlefield, the "legend rule" doesn't apply to them.
// Each other creature named Brothers Yamazaki gets +2/+2 and has haste.
pub fn card() -> CardDefinition {
    let brothers = || ObjectFilter::permanent().with(Predicate::Name("Brothers Yamazaki".into()));
    CardDefinition::creature(
        BROTHERS_YAMAZAKI,
        "Brothers Yamazaki",
        "{2}{R}",
        &["Human", "Samurai"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::bushido(1))
    .with_ability(Ability::as_long_as(
        Condition::AmountEquals {
            amount: count(brothers()),
            n: 2,
        },
        StaticAbility::LegendRuleDoesntApply { filter: brothers() },
    ))
    .with_ability(Ability::anthem(
        brothers().with_type(CardType::Creature).other(),
        2,
        2,
    ))
    .with_ability(Ability::grant(
        brothers().with_type(CardType::Creature).other(),
        Keyword::Haste,
    ))
}
