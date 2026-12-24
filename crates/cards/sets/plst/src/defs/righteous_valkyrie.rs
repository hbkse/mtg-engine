use crate::helpers::*;
use crate::ids::RIGHTEOUS_VALKYRIE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Righteous Valkyrie: Flying
// Whenever another Angel or Cleric you control enters, you gain life equal to that creature's toughness.
// As long as you have at least 7 life more than your starting life total, creatures you control get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIGHTEOUS_VALKYRIE,
        "Righteous Valkyrie",
        "{2}{W}",
        &["Angel", "Cleric"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().other().any_of(vec![
                ObjectFilter::permanent().subtype("Angel"),
                ObjectFilter::permanent().subtype("Cleric"),
            ])),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text("Whenever another Angel or Cleric you control enters, you gain life equal to that creature's toughness."),
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(Amount::LifeOf(PlayerRef::Controller)),
                Box::new(Amount::StartingLife),
            ),
            n: 7,
        },
        StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
}
