use crate::helpers::*;
use crate::ids::OKO_THIEF_OF_CROWNS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Oko, Thief of Crowns: +2: Create a Food token.
// +1: Target artifact or creature loses all abilities and becomes a green Elk creature with base power and toughness 3/3.
// −5: Exchange control of target artifact or creature you control and target creature an opponent controls with power 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        OKO_THIEF_OF_CROWNS,
        "Oko, Thief of Crowns",
        "{1}{G}{U}",
        "Oko",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::create_tokens(token("eld", token_ids::FOOD), 1),
        )
        .with_text("+2: Create a Food token."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(artifact_or_creature())],
            // Rules 613.1d-f: it keeps only supertypes, and the effect has
            // no duration.
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_types: Some(vec![CardType::Creature]),
                    set_subtypes: Some(strings(&["Elk"])),
                    set_colors: Some(vec![Color::Green]),
                    lose_all_abilities: true,
                    set_base_pt: Some((3, 3)),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("+1: Target artifact or creature loses all abilities and becomes a green Elk creature with base power and toughness 3/3."),
    )
    .with_ability(
        Ability::loyalty(
            -5,
            vec![
                TargetSpec::object(artifact_or_creature().you_control()),
                TargetSpec::object(ObjectFilter::creature().opponent_controls().max_power(3)),
            ],
            Effect::ExchangeControl {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        )
        .with_text("−5: Exchange control of target artifact or creature you control and target creature an opponent controls with power 3 or less."),
    )
}
