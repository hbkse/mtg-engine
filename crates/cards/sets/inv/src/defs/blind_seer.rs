use crate::helpers::*;
use crate::ids::BLIND_SEER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetFilter, TargetSpec};

// Blind Seer: {1}{U}: Target spell or permanent becomes the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIND_SEER,
        "Blind Seer",
        "{2}{U}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Object(ObjectFilter::spell()),
                TargetFilter::Object(ObjectFilter::permanent()),
            ]))],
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
        .with_text(
            "{1}{U}: Target spell or permanent becomes the color of your choice until end of turn.",
        ),
    )
}
