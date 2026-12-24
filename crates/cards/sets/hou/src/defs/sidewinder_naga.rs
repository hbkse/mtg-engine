use crate::helpers::*;
use crate::ids::SIDEWINDER_NAGA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sidewinder Naga: As long as you control a Desert or there is a Desert card in your graveyard, this creature gets +1/+0 and has trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIDEWINDER_NAGA,
        "Sidewinder Naga",
        "{2}{G}",
        &["Snake", "Warrior"],
        3,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::Any(vec![
            control_at_least(ObjectFilter::permanent().subtype("Desert"), 1),
            Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .subtype("Desert"),
                ),
                n: 1,
            },
        ]),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::Any(vec![
            control_at_least(ObjectFilter::permanent().subtype("Desert"), 1),
            Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .subtype("Desert"),
                ),
                n: 1,
            },
        ]),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
