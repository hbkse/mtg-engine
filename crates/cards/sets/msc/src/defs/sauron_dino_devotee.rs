use crate::helpers::*;
use crate::ids::SAURON_DINO_DEVOTEE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sauron, Dino Devotee: Flying
// Whenever Sauron enters or attacks, choose one —
// • Cure Cancer — You gain 3 life.
// • Turn People into Dinosaurs — Put a saurian counter on another target creature. It's a green Dinosaur with base power and toughness 5/5 for as long as it has a saurian counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAURON_DINO_DEVOTEE, "Sauron, Dino Devotee", "{3}{G}{G}", &["Dinosaur", "Vampire", "Villain"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered_modal(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                None,
                vec![
                    (vec![], Effect::gain_life(3)),
                    (
                        vec![TargetSpec::creature().other()],
                        Effect::seq(vec![
                            put_counters(Objects::Target(0), named("saurian"), 1),
                            // Rule 611.2b: for as long as it has a saurian
                            // counter. Rules 105.3 / 205.1a: green and
                            // Dinosaur replace its colors and creature types.
                            Effect::ForAsLongAs {
                                condition: ForAsLongAs::Matches {
                                    what: Objects::Target(0),
                                    filter: ObjectFilter::permanent().with_counter(named("saurian")),
                                },
                                effect: Box::new(Effect::until_end_of_turn(
                                    Objects::Target(0),
                                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                        set_colors: Some(vec![Color::Green]),
                                        set_subtypes: Some(vec!["Dinosaur".into()]),
                                        set_base_pt: Some((5, 5)),
                                        ..Default::default()
                                    }),
                                )),
                            },
                        ]),
                    ),
                ],
                false,
            )
            .with_text("Whenever Sauron enters or attacks, choose one —\n• Cure Cancer — You gain 3 life.\n• Turn People into Dinosaurs — Put a saurian counter on another target creature. It's a green Dinosaur with base power and toughness 5/5 for as long as it has a saurian counter on it."),
        )
}
