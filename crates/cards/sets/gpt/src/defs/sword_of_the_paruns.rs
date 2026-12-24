use crate::helpers::*;
use crate::ids::SWORD_OF_THE_PARUNS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sword of the Paruns: As long as equipped creature is tapped, tapped creatures you control get +2/+0.
// As long as equipped creature is untapped, untapped creatures you control get +0/+2.
// {3}: You may tap or untap equipped creature.
// Equip {3}
pub fn card() -> CardDefinition {
    let equipped_is = |tapped: bool| Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::creature().tapped(tapped),
    };
    CardDefinition::equipment(SWORD_OF_THE_PARUNS, "Sword of the Paruns", "{4}", "{3}")
        .with_ability(Ability::as_long_as(
            equipped_is(true),
            StaticAbility::ModifyPowerToughness {
                filter: creatures_you_control().tapped(true),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        ))
        .with_ability(Ability::as_long_as(
            equipped_is(false),
            StaticAbility::ModifyPowerToughness {
                filter: creatures_you_control().tapped(false),
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(2),
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::ChoiceOf(vec![
                        Effect::Tap(Objects::Attached),
                        Effect::Untap(Objects::Attached),
                    ])),
                },
            )
            .with_text("{3}: You may tap or untap equipped creature."),
        )
}
