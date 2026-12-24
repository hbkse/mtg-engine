use crate::helpers::*;
use crate::ids::LUDEVICS_TEST_SUBJECT_LUDEVICS_ABOMINATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;

// Ludevic's Test Subject: Defender
// {1}{U}: Put a hatchling counter on this creature. Then if there are five or more hatchling counters on it, remove all of them and transform it.
// // Ludevic's Abomination: Trample
pub fn card() -> CardDefinition {
    let hatchlings = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("hatchling")),
    };
    let abomination = CardDefinition::creature(
        LUDEVICS_TEST_SUBJECT_LUDEVICS_ABOMINATION,
        "Ludevic's Abomination",
        "",
        &["Lizard", "Horror"],
        13,
        13,
    )
    .with_color_indicator(&[Color::Blue])
    .with_keywords(&[Keyword::Trample]);
    CardDefinition::creature(
        LUDEVICS_TEST_SUBJECT_LUDEVICS_ABOMINATION,
        "Ludevic's Test Subject",
        "{1}{U}",
        &["Lizard", "Egg"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, named("hatchling"), 1),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: hatchlings(),
                        n: 5,
                    },
                    Effect::seq(vec![
                        Effect::RemoveCounters {
                            from: Objects::This,
                            counter: named("hatchling"),
                            count: hatchlings(),
                        },
                        Effect::Transform(Objects::This),
                    ]),
                ),
            ]),
        )
        .with_text("{1}{U}: Put a hatchling counter on this creature. Then if there are five or more hatchling counters on it, remove all of them and transform it."),
    )
    .with_back_face(abomination)
}
