use crate::helpers::*;
use crate::ids::GUTTERSNIPE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::ObjectFilter;

// Guttersnipe: Whenever you cast an instant or sorcery spell, this creature deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUTTERSNIPE,
        "Guttersnipe",
        "{2}{R}",
        &["Goblin", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::triggered(
        Trigger::you_cast(ObjectFilter::spell().any_type(&[Instant, Sorcery])),
        vec![],
        each_opponent_damage(2),
    ).with_text("Whenever you cast an instant or sorcery spell, this creature deals 2 damage to each opponent."))
}
