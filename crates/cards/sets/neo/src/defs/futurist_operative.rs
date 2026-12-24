use crate::helpers::*;
use crate::ids::FUTURIST_OPERATIVE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Futurist Operative: As long as this creature is tapped, it's a Human Citizen with base power and toughness 1/1 and can't be blocked.
// {2}{U}: Untap this creature.
pub fn card() -> CardDefinition {
    let tapped = || Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::attached_self().tapped(true),
    };
    CardDefinition::creature(
        FUTURIST_OPERATIVE,
        "Futurist Operative",
        "{3}{U}",
        &["Human", "Ninja"],
        3,
        4,
    )
    .with_ability(Ability::as_long_as(
        tapped(),
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                set_subtypes: Some(vec!["Human".into(), "Citizen".into()]),
                set_base_pt: Some((1, 1)),
                ..Default::default()
            },
        },
    ))
    .with_ability(Ability::as_long_as(
        tapped(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
    .with_ability(
        Ability::activated(vec![mana("{2}{U}")], vec![], Effect::Untap(Objects::This))
            .with_text("{2}{U}: Untap this creature."),
    )
}
