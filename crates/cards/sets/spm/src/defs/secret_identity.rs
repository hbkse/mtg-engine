use crate::helpers::*;
use crate::ids::SECRET_IDENTITY;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Secret Identity: Choose one —
// • Conceal — Until end of turn, target creature you control becomes a Citizen with base power and toughness 1/1 and gains hexproof.
// • Reveal — Until end of turn, target creature you control becomes a Hero with base power and toughness 3/4 and gains flying and vigilance.
// (Conceal and Reveal are mode names with no rules meaning.)
pub fn card() -> CardDefinition {
    // Rule 205.1a: the new creature type replaces its other creature types.
    let becomes = |subtype: &str, pt: (i32, i32), keywords: &[_]| {
        (
            vec![TargetSpec::creature().you_control()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_all_creature_types: true,
                    add_subtypes: strings(&[subtype]),
                    set_base_pt: Some(pt),
                    add_abilities: keywords.iter().map(|k| Ability::Keyword(*k)).collect(),
                    ..Default::default()
                }),
            ),
        )
    };
    CardDefinition::instant(SECRET_IDENTITY, "Secret Identity", "{U}").modal(vec![
        becomes("Citizen", (1, 1), &[Hexproof]),
        becomes("Hero", (3, 4), &[Flying, Vigilance]),
    ])
}
