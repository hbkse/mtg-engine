use crate::helpers::*;
use crate::ids::AVACYNIAN_MISSIONARIES_LUNARCH_INQUISITORS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Avacynian Missionaries: At the beginning of your end step, if this creature is equipped, transform it.
// // Lunarch Inquisitors: When this creature transforms into Lunarch Inquisitors, you may exile another target creature until this creature leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVACYNIAN_MISSIONARIES_LUNARCH_INQUISITORS,
        "Avacynian Missionaries",
        "{3}{W}",
        &["Human", "Cleric"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            you_control_one(ObjectFilter::attached_self().equipped(true)),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("At the beginning of your end step, if this creature is equipped, transform it."),
    )
    .with_back_face(
        CardDefinition::creature(
            AVACYNIAN_MISSIONARIES_LUNARCH_INQUISITORS,
            "Lunarch Inquisitors",
            "",
            &["Human", "Cleric"],
            4,
            4,
        )
        .with_color_indicator(&[Color::White])
        .with_ability(
            Ability::triggered(
                Trigger::transforms_into_this(),
                vec![TargetSpec::object(ObjectFilter::creature().other())],
                Effect::Optional {
                    effect: Box::new(Effect::Exile {
                        what: Objects::Target(0),
                        until_source_leaves: true,
                    }),
                },
            )
            .with_text("When this creature transforms into Lunarch Inquisitors, you may exile another target creature until this creature leaves the battlefield."),
        ),
    )
}
