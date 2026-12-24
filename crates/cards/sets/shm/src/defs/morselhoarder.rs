use crate::helpers::*;
use crate::ids::MORSELHOARDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Morselhoarder: This creature enters with two -1/-1 counters on it.
// Remove a -1/-1 counter from this creature: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MORSELHOARDER,
        "Morselhoarder",
        "{4}{R/G}{R/G}",
        &["Elemental"],
        6,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(Ability::mana_ability(
        vec![Cost::RemoveCounters {
            counter: CounterKind::MinusOneMinusOne,
            count: 1,
        }],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
