use crate::helpers::*;
use crate::ids::HEIRLOOM_AUNTIE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Heirloom Auntie: This creature enters with two -1/-1 counters on it.
// Whenever another creature you control dies, surveil 1, then remove a -1/-1 counter from this creature. (To surveil 1, look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEIRLOOM_AUNTIE,
        "Heirloom Auntie",
        "{2}{B}",
        &["Goblin", "Warlock"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![],
            Effect::seq(vec![
                Effect::surveil(1),
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("Whenever another creature you control dies, surveil 1, then remove a -1/-1 counter from this creature."),
    )
}
