use crate::ids::WEARY_PRISONER_WRATHFUL_JAILBREAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Weary Prisoner: Defender
// Daybound
// // Wrathful Jailbreaker: This creature attacks each combat if able.
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEARY_PRISONER_WRATHFUL_JAILBREAKER,
        "Weary Prisoner",
        "{3}{R}",
        &["Human", "Werewolf"],
        2,
        6,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            WEARY_PRISONER_WRATHFUL_JAILBREAKER,
            "Wrathful Jailbreaker",
            "",
            &["Werewolf"],
            6,
            6,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
        .with_ability(Ability::nightbound()),
    )
}
