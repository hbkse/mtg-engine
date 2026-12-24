use crate::helpers::*;
use crate::ids::CHANDRAS_EMBERLING;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Chandra's Emberling: Haste. Whenever you cast a noncreature spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANDRAS_EMBERLING,
        "Chandra's Emberling",
        "{2}{R}",
        &["Gremlin", "Elemental"],
        2,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you cast a noncreature spell, put a +1/+1 counter on this creature."),
    )
}
