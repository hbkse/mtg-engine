use crate::helpers::*;
use crate::ids::DEEPROOT_CHAMPION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Deeproot Champion: Whenever you cast a noncreature spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPROOT_CHAMPION,
        "Deeproot Champion",
        "{1}{G}",
        &["Merfolk", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you cast a noncreature spell, put a +1/+1 counter on this creature."),
    )
}
