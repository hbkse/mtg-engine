use crate::ids::PRISMATIC_LACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Prismatic Lace: Target permanent becomes the color or colors of your choice. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PRISMATIC_LACE, "Prismatic Lace", "{U}").spell(
        vec![TargetSpec::permanent()],
        Effect::seq(vec![
            Effect::ChooseColors,
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_chosen_color: true,
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        ]),
    )
}
