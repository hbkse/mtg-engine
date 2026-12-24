use crate::ids::PRISMWAKE_MERROW;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Prismwake Merrow: Flash
// When this creature enters, target permanent becomes the color or colors of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRISMWAKE_MERROW,
        "Prismwake Merrow",
        "{2}{U}",
        &["Merfolk", "Wizard"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::permanent()],
            Effect::seq(vec![
                Effect::ChooseColors,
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
        .with_text("When this creature enters, target permanent becomes the color or colors of your choice until end of turn."),
    )
}
