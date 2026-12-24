use crate::ids::SPELL_SNARE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spell Snare: Counter target spell with mana value 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPELL_SNARE, "Spell Snare", "{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell().mana_value(2))],
        Effect::counter(0),
    )
}
