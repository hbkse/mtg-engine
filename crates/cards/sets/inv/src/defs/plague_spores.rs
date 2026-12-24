use crate::ids::PLAGUE_SPORES;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Plague Spores: Destroy target nonblack creature and target land. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLAGUE_SPORES, "Plague Spores", "{4}{B}{R}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().not_color(Color::Black)),
            // Rule 115.3: a second "target": a creature land can be both.
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land)).separate_word(),
        ],
        // One destruction of both at once.
        Effect::destroy_no_regeneration(Objects::EachTarget),
    )
}
