use crate::ids::EXTINGUISH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Extinguish: Counter target sorcery spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXTINGUISH, "Extinguish", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_type(CardType::Sorcery),
        )],
        Effect::counter(0),
    )
}
