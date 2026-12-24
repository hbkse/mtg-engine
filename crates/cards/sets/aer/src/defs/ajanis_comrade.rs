use crate::helpers::*;
use crate::ids::AJANIS_COMRADE;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Ajani's Comrade: Trample
// At the beginning of combat on your turn, if you control an Ajani planeswalker, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AJANIS_COMRADE,
        "Ajani's Comrade",
        "{1}{G}",
        &["Elf", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            control_at_least(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .subtype("Ajani"),
                1,
            ),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("At the beginning of combat on your turn, if you control an Ajani planeswalker, put a +1/+1 counter on this creature."),
    )
}
