use crate::helpers::*;
use crate::ids::SKINSHIFTER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword, SpellMode};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Skinshifter: {G}: Choose one. Activate only once each turn.
// • Until end of turn, this creature becomes a Rhino with base power and
//   toughness 4/4 and gains trample.
// • Until end of turn, this creature becomes a Bird with base power and
//   toughness 2/2 and gains flying.
// • Until end of turn, this creature becomes a Plant with base power and
//   toughness 0/8.
pub fn card() -> CardDefinition {
    // Rule 205.1a: "becomes a Rhino" replaces its creature types.
    let becomes = |subtype: &str, pt: (i32, i32), keywords: &[Keyword]| {
        SpellMode::new(
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(vec![subtype.into()]),
                    set_base_pt: Some(pt),
                    add_abilities: keywords.iter().map(|k| Ability::Keyword(*k)).collect(),
                    ..Default::default()
                }),
            ),
        )
    };
    CardDefinition::creature(
        SKINSHIFTER,
        "Skinshifter",
        "{1}{G}",
        &["Human", "Shaman"],
        1,
        1,
    )
    .with_ability(
        // Rules 700.2 / 700.2a: the mode is chosen as it's activated.
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            modes: vec![
                becomes("Rhino", (4, 4), &[Keyword::Trample]),
                becomes("Bird", (2, 2), &[Keyword::Flying]),
                becomes("Plant", (0, 8), &[]),
            ],
            ..ActivatedAbility::new(vec![mana("{G}")], vec![], Effect::seq(vec![]))
        })
        .with_text("{G}: Choose one. Activate only once each turn."),
    )
}
