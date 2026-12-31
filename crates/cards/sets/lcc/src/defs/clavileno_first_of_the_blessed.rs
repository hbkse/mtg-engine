use crate::helpers::*;
use crate::ids::CLAVILENO_FIRST_OF_THE_BLESSED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Clavileño, First of the Blessed: Whenever you attack, target attacking Vampire that isn't a Demon becomes a Demon in addition to its other types. It gains "When this creature dies, draw a card and create a tapped 4/3 white and black Vampire Demon creature token with flying."
pub fn card() -> CardDefinition {
    let dies = Ability::when_dies(Effect::seq(vec![
        Effect::draw(1),
        Effect::create_tokens(token("lci", token_ids::VAMPIRE_DEMON), 1).tokens_tapped(),
    ]))
    .with_text("When this creature dies, draw a card and create a tapped 4/3 white and black Vampire Demon creature token with flying.");
    CardDefinition::creature(
        CLAVILENO_FIRST_OF_THE_BLESSED,
        "Clavileño, First of the Blessed",
        "{1}{W}{B}",
        &["Vampire", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .attacking()
                    .subtype("Vampire")
                    .not_subtype("Demon"),
            )],
            // Rule 611.2a: no duration, so both last.
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_subtypes: vec!["Demon".to_string()],
                    add_abilities: vec![dies],
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("Whenever you attack, target attacking Vampire that isn't a Demon becomes a Demon in addition to its other types. It gains \"When this creature dies, draw a card and create a tapped 4/3 white and black Vampire Demon creature token with flying.\""),
    )
}
