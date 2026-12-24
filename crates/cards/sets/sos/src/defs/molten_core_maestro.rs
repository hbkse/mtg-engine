use crate::helpers::*;
use crate::ids::MOLTEN_CORE_MAESTRO;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType::*;

// Molten-Core Maestro: Menace
// Opus — Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature. If five or more mana was spent to cast that spell, add an amount of {R} equal to this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOLTEN_CORE_MAESTRO, "Molten-Core Maestro", "{1}{R}", &["Goblin", "Bard"], 2, 2)
        .with_keywords(&[Menace])
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::seq(vec![
                    Effect::plus_one_counters_on_self(1),
                    Effect::when(
                        five_or_more_mana_spent(Objects::Triggering),
                        Effect::produce(ManaProduce::ChoiceCounted {
                            options: vec![Red],
                            count: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Power,
                            },
                        }),
                    ),
                ]),
            )
            .with_text("Opus — Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature. If five or more mana was spent to cast that spell, add an amount of {R} equal to this creature's power."),
        )
}
