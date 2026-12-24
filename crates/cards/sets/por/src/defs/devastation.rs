use crate::ids::DEVASTATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Devastation: Destroy all creatures and lands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEVASTATION, "Devastation", "{5}{R}{R}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Land]),
        )),
    )
}
