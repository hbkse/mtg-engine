use crate::ids::THE_WONDROUS_WASP;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// The Wondrous Wasp: Flash
// Flying
// Wasp's Sting — When The Wondrous Wasp enters, tap up to one target creature. It loses all abilities for as long as The Wondrous Wasp remains on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_WONDROUS_WASP,
        "The Wondrous Wasp",
        "{1}{U}",
        &["Human", "Hero"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                // Rule 611.2b: the effect lasts while the Wasp remains on
                // the battlefield.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::SourceRemainsOnBattlefield,
                    effect: Box::new(Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            lose_all_abilities: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    }),
                },
            ]),
        )
        .with_text("Wasp's Sting — When The Wondrous Wasp enters, tap up to one target creature. It loses all abilities for as long as The Wondrous Wasp remains on the battlefield."),
    )
}
