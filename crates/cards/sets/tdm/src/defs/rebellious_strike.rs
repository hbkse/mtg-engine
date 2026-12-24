use crate::ids::REBELLIOUS_STRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Rebellious Strike: Target creature gets +3/+0 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REBELLIOUS_STRIKE, "Rebellious Strike", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, 3, 0), Effect::draw(1)]),
    )
}
