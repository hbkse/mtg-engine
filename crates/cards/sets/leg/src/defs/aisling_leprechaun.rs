use crate::ids::AISLING_LEPRECHAUN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Aisling Leprechaun: Whenever this creature blocks or becomes blocked by a creature, that creature becomes green.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AISLING_LEPRECHAUN,
        "Aisling Leprechaun",
        "{G}",
        &["Faerie"],
        1,
        1,
    )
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
            Effect::Continuous {
                what: Objects::Triggering,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::Green]),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("Whenever this creature blocks or becomes blocked by a creature, that creature becomes green."),
    )
}
