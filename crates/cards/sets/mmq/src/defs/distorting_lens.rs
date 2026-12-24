use crate::ids::DISTORTING_LENS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Distorting Lens: {T}: Target permanent becomes the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DISTORTING_LENS, "Distorting Lens", "{2}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::permanent()],
            Effect::seq(vec![
                Effect::ChooseColor,
                // Rules 608.2d / 611.2c: the color chosen is fixed into the
                // effect as it's created.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_chosen_color: true,
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            ]),
        )
        .with_text("{T}: Target permanent becomes the color of your choice until end of turn."),
    )
}
