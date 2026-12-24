use crate::ids::SUNLANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sunlance: Sunlance deals 3 damage to target nonwhite creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUNLANCE, "Sunlance", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Color::White),
        )],
        Effect::damage(3, 0),
    )
}
