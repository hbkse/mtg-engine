use crate::helpers::*;
use crate::ids::HAPHAZARD_BOMBARDMENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Haphazard Bombardment: When this enchantment enters, choose four nonenchantment permanents you don't control and put an aim counter on each of them.
// At the beginning of your end step, if two or more permanents you don't control have an aim counter on them, destroy one of those permanents at random.
pub fn card() -> CardDefinition {
    let aimed = || {
        ObjectFilter::permanent()
            .opponent_controls()
            .with_counter(named("aim"))
    };
    CardDefinition::enchantment(HAPHAZARD_BOMBARDMENT, "Haphazard Bombardment", "{5}{R}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                // Rule 115.10: chosen, not targeted (hexproof doesn't stop it).
                Effect::choose_objects(
                    mtg_engine_core::effect::PlayerRef::Controller,
                    ObjectFilter::permanent()
                        .not_type(CardType::Enchantment)
                        .opponent_controls(),
                    4,
                ).named("chosen"),
                put_counters(Objects::named("chosen"), named("aim"), 1),
            ]))
            .with_text("When this enchantment enters, choose four nonenchantment permanents you don't control and put an aim counter on each of them."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::AmountAtLeast {
                    amount: count(aimed()),
                    n: 2,
                },
                vec![],
                Effect::seq(vec![
                    // Ruling: from among those without indestructible.
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(aimed()),
                        filter: ObjectFilter::permanent().without_keyword(Keyword::Indestructible),
                        count: 1,
                    }.named("chosen"),
                    Effect::Destroy(Objects::named("chosen")),
                ]),
            )
            .with_text("At the beginning of your end step, if two or more permanents you don't control have an aim counter on them, destroy one of those permanents at random."),
        )
}
