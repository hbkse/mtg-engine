use crate::helpers::*;
use crate::ids::FUNGUSAUR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Fungusaur: Whenever this creature is dealt damage, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FUNGUSAUR,
        "Fungusaur",
        "{3}{G}",
        &["Fungus", "Dinosaur"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever this creature is dealt damage, put a +1/+1 counter on it."),
    )
}
