use crate::helpers::*;
use crate::ids::TRIGON_OF_CORRUPTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Trigon of Corruption: This artifact enters with three charge counters on it.
// {B}{B}, {T}: Put a charge counter on this artifact.
// {2}, {T}, Remove a charge counter from this artifact: Put a -1/-1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TRIGON_OF_CORRUPTION, "Trigon of Corruption", "{4}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{B}{B}"), Cost::Tap],
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("{B}{B}, {T}: Put a charge counter on this artifact."),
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
                vec![TargetSpec::creature()],
                put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
            )
            .with_text("{2}, {T}, Remove a charge counter from this artifact: Put a -1/-1 counter on target creature."),
        )
}
