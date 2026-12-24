use crate::ids::AMOEBOID_CHANGELING;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Amoeboid Changeling: Changeling (This card is every creature type.)
// {T}: Target creature gains all creature types until end of turn.
// {T}: Target creature loses all creature types until end of turn.
pub fn card() -> CardDefinition {
    let types = |changes: CharacteristicChanges| {
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(changes),
        )
    };
    CardDefinition::creature(
        AMOEBOID_CHANGELING,
        "Amoeboid Changeling",
        "{1}{U}",
        &["Shapeshifter"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Changeling])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            types(CharacteristicChanges {
                all_creature_types: true,
                ..Default::default()
            }),
        )
        .with_text("{T}: Target creature gains all creature types until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            types(CharacteristicChanges {
                lose_all_creature_types: true,
                ..Default::default()
            }),
        )
        .with_text("{T}: Target creature loses all creature types until end of turn."),
    )
}
