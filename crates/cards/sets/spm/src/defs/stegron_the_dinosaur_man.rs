use crate::helpers::*;
use crate::ids::STEGRON_THE_DINOSAUR_MAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Stegron the Dinosaur Man: Menace (This creature can't be blocked except by two or more creatures.)
// Dinosaur Formula — {1}{R}, Discard this card: Until end of turn, target creature you control gets +3/+1 and becomes a Dinosaur in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEGRON_THE_DINOSAUR_MAN,
        "Stegron the Dinosaur Man",
        "{4}{R}",
        &["Dinosaur", "Villain"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        // Rule 113.6j: the discard cost makes it work from the hand.
        Ability::activated(
            vec![mana("{1}{R}"), Cost::DiscardThis],
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::pump(0, 3, 1),
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_subtypes: strings(&["Dinosaur"]),
                        ..Default::default()
                    }),
                ),
            ]),
        )
        .with_text("Dinosaur Formula — {1}{R}, Discard this card: Until end of turn, target creature you control gets +3/+1 and becomes a Dinosaur in addition to its other types."),
    )
}
