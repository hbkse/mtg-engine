use crate::helpers::*;
use crate::ids::KAMBAL_CONSUL_OF_ALLOCATION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;

// Kambal, Consul of Allocation: Whenever an opponent casts a noncreature spell, that player loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMBAL_CONSUL_OF_ALLOCATION,
        "Kambal, Consul of Allocation",
        "{1}{W}{B}",
        &["Human", "Advisor"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, noncreature_spell()),
            vec![],
            drain(2),
        )
        .with_text("Whenever an opponent casts a noncreature spell, that player loses 2 life and you gain 2 life."),
    )
}
