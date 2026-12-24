use crate::helpers::*;
use crate::ids::DISCIPLE_OF_KANGEE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Disciple of Kangee: {U}, {T}: Target creature gains flying and becomes blue until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISCIPLE_OF_KANGEE,
        "Disciple of Kangee",
        "{2}{W}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_colors: Some(vec![Color::Blue]),
                        ..Default::default()
                    }),
                ),
            ]),
        )
        .with_text("{U}, {T}: Target creature gains flying and becomes blue until end of turn."),
    )
}
