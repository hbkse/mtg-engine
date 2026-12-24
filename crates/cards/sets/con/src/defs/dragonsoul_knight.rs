use crate::helpers::*;
use crate::ids::DRAGONSOUL_KNIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Dragonsoul Knight: First strike
// {W}{U}{B}{R}{G}: Until end of turn, this creature becomes a Dragon, gets +5/+3, and gains flying and trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONSOUL_KNIGHT,
        "Dragonsoul Knight",
        "{2}{R}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::activated(
            vec![mana("{W}{U}{B}{R}{G}")],
            vec![],
            Effect::seq(vec![
                // Rule 205.1b: it stops being a Human Knight.
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_all_creature_types: true,
                        add_subtypes: vec!["Dragon".to_string()],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(5),
                    toughness: Amount::Fixed(3),
                },
                Effect::gain_keyword(Objects::This, Keyword::Flying),
                Effect::gain_keyword(Objects::This, Keyword::Trample),
            ]),
        )
        .with_text("{W}{U}{B}{R}{G}: Until end of turn, this creature becomes a Dragon, gets +5/+3, and gains flying and trample."),
    )
}
