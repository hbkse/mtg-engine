use crate::helpers::*;
use crate::ids::HOUND_TAMER_UNTAMED_PUP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Hound Tamer: Trample
// {3}{G}: Put a +1/+1 counter on target creature.
// Daybound
// // Untamed Pup: Trample
// Other Wolves and Werewolves you control have trample.
// {3}{G}: Put a +1/+1 counter on target creature.
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOUND_TAMER_UNTAMED_PUP,
        "Hound Tamer",
        "{2}{G}",
        &["Human", "Werewolf"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}")],
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{3}{G}: Put a +1/+1 counter on target creature."),
    )
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            HOUND_TAMER_UNTAMED_PUP,
            "Untamed Pup",
            "",
            &["Werewolf"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::grant(
            ObjectFilter::permanent()
                .you_control()
                .with(Predicate::Subtype(vec!["Wolf".into(), "Werewolf".into()]))
                .other(),
            Keyword::Trample,
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{G}")],
                vec![TargetSpec::creature()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{3}{G}: Put a +1/+1 counter on target creature."),
        )
        .with_ability(Ability::nightbound()),
    )
}
