use crate::helpers::*;
use crate::ids::KAMAHL_HEART_OF_KROSA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::turn::Step;

// Kamahl, Heart of Krosa: At the beginning of combat on your turn, creatures you control get +3/+3 and gain trample until end of turn.
// {1}{G}: Until end of turn, target land you control becomes a 1/1 Elemental creature with vigilance, indestructible, and haste. It's still a land.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMAHL_HEART_OF_KROSA,
        "Kamahl, Heart of Krosa",
        "{6}{G}{G}",
        &["Human", "Druid"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: Amount::Fixed(3),
                    toughness: Amount::Fixed(3),
                },
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
            ]),
        )
        .with_text("At the beginning of combat on your turn, creatures you control get +3/+3 and gain trample until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![land_you_control()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Elemental".to_string()],
                    set_base_pt: Some((1, 1)),
                    add_abilities: vec![
                        Ability::Keyword(Keyword::Vigilance),
                        Ability::Keyword(Keyword::Indestructible),
                        Ability::Keyword(Keyword::Haste),
                    ],
                    ..Default::default()
                }),
            ),
        )
        .with_text("{1}{G}: Until end of turn, target land you control becomes a 1/1 Elemental creature with vigilance, indestructible, and haste. It's still a land."),
    )
}
