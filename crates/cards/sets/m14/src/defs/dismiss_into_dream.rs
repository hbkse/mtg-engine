use crate::ids::DISMISS_INTO_DREAM;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dismiss into Dream: Each creature your opponents control is an Illusion in addition to its other types and has "When this creature becomes the target of a spell or ability, sacrifice it."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DISMISS_INTO_DREAM, "Dismiss into Dream", "{6}{U}").with_ability(
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature().opponent_controls(),
            changes: CharacteristicChanges {
                add_subtypes: vec!["Illusion".into()],
                add_abilities: vec![Ability::triggered(
                    Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
                    vec![],
                    Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
                )
                .with_text(
                    "When this creature becomes the target of a spell or ability, sacrifice it.",
                )],
                ..Default::default()
            },
        }),
    )
}
