use crate::ids::LEERING_GARGOYLE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Leering Gargoyle: Flying
// {T}: This creature gets -2/+2 and loses flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEERING_GARGOYLE,
        "Leering Gargoyle",
        "{1}{W}{U}",
        &["Gargoyle"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(-2, 2),
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Flying],
                        ..Default::default()
                    }),
                ),
            ]),
        )
        .with_text("{T}: This creature gets -2/+2 and loses flying until end of turn."),
    )
}
