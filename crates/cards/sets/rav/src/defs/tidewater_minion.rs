use crate::helpers::*;
use crate::ids::TIDEWATER_MINION;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tidewater Minion: Defender (This creature can't attack.)
// {4}: This creature loses defender until end of turn.
// {T}: Untap target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIDEWATER_MINION,
        "Tidewater Minion",
        "{3}{U}{U}",
        &["Elemental", "Minion"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![mana("{4}")],
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Defender],
                    ..Default::default()
                }),
            ),
        )
        .with_text("{4}: This creature loses defender until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}: Untap target permanent."),
    )
}
