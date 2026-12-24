use crate::helpers::*;
use crate::ids::AGELESS_SENTINELS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Ageless Sentinels: Defender (This creature can't attack.)
// Flying
// When this creature blocks, it becomes a Bird Giant, and it loses defender. (It's no longer a Wall. This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGELESS_SENTINELS,
        "Ageless Sentinels",
        "{3}{W}",
        &["Wall"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::Continuous {
                what: Objects::This,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(strings(&["Bird", "Giant"])),
                    lose_keywords: vec![Keyword::Defender],
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("When this creature blocks, it becomes a Bird Giant, and it loses defender."),
    )
}
