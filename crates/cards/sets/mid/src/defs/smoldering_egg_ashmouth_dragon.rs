use crate::helpers::*;
use crate::ids::SMOLDERING_EGG_ASHMOUTH_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Smoldering Egg: Defender
// Whenever you cast an instant or sorcery spell, put a number of ember counters on this creature equal to the amount of mana spent to cast that spell. Then if this creature has seven or more ember counters on it, remove them and transform this creature.
// // Ashmouth Dragon: Flying
// Whenever you cast an instant or sorcery spell, this creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMOLDERING_EGG_ASHMOUTH_DRAGON,
        "Smoldering Egg",
        "{1}{R}",
        &["Dragon", "Egg"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("ember"),
                    count: mana_spent_on(Objects::Triggering),
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("ember")),
                        },
                        n: 7,
                    },
                    Effect::seq(vec![
                        Effect::RemoveAllCounters(Objects::This),
                        Effect::Transform(Objects::This),
                    ]),
                ),
            ]),
        )
        .with_text("Whenever you cast an instant or sorcery spell, put a number of ember counters on this creature equal to the amount of mana spent to cast that spell. Then if this creature has seven or more ember counters on it, remove them and transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            SMOLDERING_EGG_ASHMOUTH_DRAGON,
            "Ashmouth Dragon",
            "",
            &["Dragon"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Red])
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("Whenever you cast an instant or sorcery spell, this creature deals 2 damage to any target."),
        ),
    )
}
