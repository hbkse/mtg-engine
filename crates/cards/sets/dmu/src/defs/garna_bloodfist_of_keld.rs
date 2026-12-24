use crate::helpers::*;
use crate::ids::GARNA_BLOODFIST_OF_KELD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Garna, Bloodfist of Keld: Whenever another creature you control dies, draw a card if it was attacking. Otherwise, Garna deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARNA_BLOODFIST_OF_KELD,
        "Garna, Bloodfist of Keld",
        "{1}{B}{R}{R}",
        &["Human", "Berserker"],
        4,
        3,
    )
    .legendary()
    .with_ability(Ability::triggered(
        Trigger::dies(creatures_you_control().other()),
        vec![],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any).attacking(),
            },
            Effect::draw(1),
            each_opponent_damage(1),
        ),
    ).with_text("Whenever another creature you control dies, draw a card if it was attacking. Otherwise, Garna deals 1 damage to each opponent."))
}
