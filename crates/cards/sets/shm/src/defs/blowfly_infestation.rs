use crate::helpers::*;
use crate::ids::BLOWFLY_INFESTATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blowfly Infestation: Whenever a creature dies, if it had a -1/-1 counter on it, put a -1/-1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BLOWFLY_INFESTATION, "Blowfly Infestation", "{2}{B}").with_ability(
        Ability::triggered(
            // Rule 603.10a: judged as the creature last existed on the
            // battlefield, counters included.
            Trigger::dies(ObjectFilter::creature().with_counter(CounterKind::MinusOneMinusOne)),
            vec![TargetSpec::creature()],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("Whenever a creature dies, if it had a -1/-1 counter on it, put a -1/-1 counter on target creature."),
    )
}
