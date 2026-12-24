use crate::helpers::*;
use crate::ids::REPTIL_DINOMORPHER;
use mtg_engine_core::ability::{Ability, Keyword, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Reptil, Dinomorpher: Brontosaurus — {3}: Until end of turn, Reptil becomes a Dinosaur Hero with base power and toughness 3/5 and gains reach and vigilance.
// Tyrannosaurus Rex — {6}: Until end of turn, Reptil becomes a Dinosaur Hero with base power and toughness 6/6 and gains trample.
pub fn card() -> CardDefinition {
    // Rule 205.1a: "becomes a Dinosaur Hero" replaces his creature types.
    let becomes = |pt: (i32, i32), keywords: &[Keyword]| {
        Effect::until_end_of_turn(
            Objects::This,
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_subtypes: Some(vec!["Dinosaur".into(), "Hero".into()]),
                set_base_pt: Some(pt),
                add_abilities: keywords.iter().map(|k| Ability::Keyword(*k)).collect(),
                ..Default::default()
            }),
        )
    };
    CardDefinition::creature(
        REPTIL_DINOMORPHER,
        "Reptil, Dinomorpher",
        "{G}",
        &["Human", "Hero"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(vec![mana("{3}")], vec![], becomes((3, 5), &[Reach, Vigilance]))
            .with_text("Brontosaurus — {3}: Until end of turn, Reptil becomes a Dinosaur Hero with base power and toughness 3/5 and gains reach and vigilance."),
    )
    .with_ability(
        Ability::activated(vec![mana("{6}")], vec![], becomes((6, 6), &[Trample]))
            .with_text("Tyrannosaurus Rex — {6}: Until end of turn, Reptil becomes a Dinosaur Hero with base power and toughness 6/6 and gains trample."),
    )
}
