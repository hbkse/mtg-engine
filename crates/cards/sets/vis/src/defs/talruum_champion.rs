use crate::ids::TALRUUM_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Talruum Champion: First strike
// Whenever this creature blocks or becomes blocked by a creature, that creature loses first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALRUUM_CHAMPION,
        "Talruum Champion",
        "{4}{R}",
        &["Minotaur"],
        3,
        3,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    blocked: None,
                },
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    by: None,
                },
            ]),
            vec![],
            Effect::until_end_of_turn(
                Objects::Triggering,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::FirstStrike],
                    ..Default::default()
                }),
            ),
        )
        .with_text("Whenever this creature blocks or becomes blocked by a creature, that creature loses first strike until end of turn."),
    )
}
