use crate::helpers::*;
use crate::ids::VEDALKEN_ANATOMIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Vedalken Anatomist: {2}{U}, {T}: Put a -1/-1 counter on target creature. You may tap or untap that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEDALKEN_ANATOMIST,
        "Vedalken Anatomist",
        "{2}{U}",
        &["Phyrexian", "Vedalken", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
                Effect::Optional {
                    effect: Box::new(Effect::ChoiceOf(vec![
                        Effect::Tap(Objects::Target(0)),
                        Effect::Untap(Objects::Target(0)),
                    ])),
                },
            ]),
        )
        .with_text("{2}{U}, {T}: Put a -1/-1 counter on target creature. You may tap or untap that creature."),
    )
}
