use crate::ids::AFFLICT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Afflict: Target creature gets -1/-1 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AFFLICT, "Afflict", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, -1, -1), Effect::draw(1)]),
    )
}
