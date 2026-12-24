use crate::helpers::*;
use crate::ids::SPELLGORGER_WEIRD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Spellgorger Weird: Whenever you cast a noncreature spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPELLGORGER_WEIRD,
        "Spellgorger Weird",
        "{2}{R}",
        &["Weird"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you cast a noncreature spell, put a +1/+1 counter on this creature."),
    )
}
