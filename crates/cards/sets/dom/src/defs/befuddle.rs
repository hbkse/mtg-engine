use crate::ids::BEFUDDLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Befuddle: Target creature gets -4/-0 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BEFUDDLE, "Befuddle", "{2}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, -4, 0), Effect::draw(1)]),
    )
}
