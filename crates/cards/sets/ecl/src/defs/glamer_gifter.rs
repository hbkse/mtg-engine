use crate::ids::GLAMER_GIFTER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Glamer Gifter: Flash
// Flying
// When this creature enters, choose up to one other target creature. Until end of turn, that creature has base power and toughness 4/4 and gains all creature types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLAMER_GIFTER,
        "Glamer Gifter",
        "{1}{U}",
        &["Faerie", "Wizard"],
        1,
        2,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().other().optional()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    all_creature_types: true,
                    set_base_pt: Some((4, 4)),
                    ..Default::default()
                }),
            ),
        )
        .with_text("When this creature enters, choose up to one other target creature. Until end of turn, that creature has base power and toughness 4/4 and gains all creature types."),
    )
}
