use crate::helpers::*;
use crate::ids::PYROCERATOPS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Pyroceratops: Trample
// Whenever you cast a noncreature spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PYROCERATOPS,
        "Pyroceratops",
        "{3}{R}",
        &["Elemental", "Dinosaur"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you cast a noncreature spell, put a +1/+1 counter on this creature."),
    )
}
