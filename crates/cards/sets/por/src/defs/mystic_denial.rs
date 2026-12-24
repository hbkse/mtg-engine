use crate::ids::MYSTIC_DENIAL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mystic Denial: Counter target creature or sorcery spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MYSTIC_DENIAL, "Mystic Denial", "{1}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().any_type(&[CardType::Creature, CardType::Sorcery]),
        )],
        Effect::counter(0),
    )
}
