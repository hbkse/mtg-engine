use crate::helpers::*;
use crate::ids::GREENSLEEVES_MARO_SORCERER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Greensleeves, Maro-Sorcerer: Protection from planeswalkers and from Wizards
// Greensleeves's power and toughness are each equal to the number of lands you control.
// Landfall — Whenever a land you control enters, create a 3/3 green Badger creature token.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(
        GREENSLEEVES_MARO_SORCERER,
        "Greensleeves, Maro-Sorcerer",
        "{3}{G}{G}",
        &["Elemental", "Sorcerer"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    // Rule 702.16g: two protection abilities.
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Planeswalker),
    ))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Wizard"),
    ))
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: lands(),
            toughness: lands(),
        },
    ))
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::create_tokens(token("dmu", token_ids::BADGER), 1),
        )
        .with_text("Landfall — Whenever a land you control enters, create a 3/3 green Badger creature token."),
    )
}
