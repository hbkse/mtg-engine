use crate::helpers::*;
use crate::ids::GARGOYLE_SENTINEL;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Gargoyle Sentinel: Defender (This creature can't attack.)
// {3}: Until end of turn, this creature loses defender and gains flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARGOYLE_SENTINEL,
        "Gargoyle Sentinel",
        "{3}",
        &["Gargoyle"],
        3,
        3,
    )
    .also_type(Artifact)
    .with_keywords(&[Defender])
    .with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![],
            // Rule 613.1f: both in layer 6.
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Defender],
                    add_abilities: vec![Ability::Keyword(Flying)],
                    ..Default::default()
                }),
            ),
        )
        .with_text("{3}: Until end of turn, this creature loses defender and gains flying."),
    )
}
