use crate::ids::EXCLUDE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Exclude: Counter target creature spell.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXCLUDE, "Exclude", "{2}{U}").spell(
        vec![TargetSpec::creature_spell()],
        Effect::seq(vec![Effect::counter(0), Effect::draw(1)]),
    )
}
