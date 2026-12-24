use crate::ids::ELDER_LAND_WURM;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Elder Land Wurm: Defender, trample
// When this creature blocks, it loses defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELDER_LAND_WURM,
        "Elder Land Wurm",
        "{4}{W}{W}{W}",
        &["Dragon", "Wurm"],
        5,
        5,
    )
    .with_keywords(&[Defender, Trample])
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            // No duration: it loses defender for as long as it stays on the
            // battlefield (611.2a).
            Effect::Continuous {
                what: Objects::This,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Defender],
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("When this creature blocks, it loses defender."),
    )
}
