use crate::helpers::*;
use crate::ids::WISHFUL_MERFOLK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Wishful Merfolk: Defender
// {1}{U}: This creature loses defender and becomes a Human until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WISHFUL_MERFOLK,
        "Wishful Merfolk",
        "{1}{U}",
        &["Merfolk"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Defender],
                    set_subtypes: Some(strings(&["Human"])),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{1}{U}: This creature loses defender and becomes a Human until end of turn."),
    )
}
