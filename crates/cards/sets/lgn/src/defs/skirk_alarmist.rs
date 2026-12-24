use crate::helpers::*;
use crate::ids::SKIRK_ALARMIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skirk Alarmist: Haste
// {T}: Turn target face-down creature you control face up. At the beginning of the next end step, sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKIRK_ALARMIST,
        "Skirk Alarmist",
        "{1}{R}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().you_control().face_down(true),
            )],
            Effect::seq(vec![
                Effect::TurnFaceUp(Objects::Target(0)),
                at_next_end_step(Effect::sacrifice(Objects::Target(0))),
            ]),
        )
        .with_text("{T}: Turn target face-down creature you control face up. At the beginning of the next end step, sacrifice it."),
    )
}
