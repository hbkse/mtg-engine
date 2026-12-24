use crate::helpers::*;
use crate::ids::TRIGON_OF_THOUGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Trigon of Thought: This artifact enters with three charge counters on it.
// {U}{U}, {T}: Put a charge counter on this artifact.
// {2}, {T}, Remove a charge counter from this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TRIGON_OF_THOUGHT, "Trigon of Thought", "{5}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{U}{U}"), Cost::Tap],
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("{U}{U}, {T}: Put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("charge"),
                        count: 1,
                    },
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}, {T}, Remove a charge counter from this artifact: Draw a card."),
        )
}
