use crate::ids::EVAPORATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Evaporate: Evaporate deals 1 damage to each white and/or blue creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EVAPORATE, "Evaporate", "{2}{R}").spell(
        vec![],
        Effect::damage(
            1,
            DamageTo::Each(
                ObjectFilter::creature()
                    .color(Color::White)
                    .color(Color::Blue),
            ),
        ),
    )
}
