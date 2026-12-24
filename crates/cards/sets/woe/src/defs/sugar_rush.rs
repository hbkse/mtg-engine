use crate::ids::SUGAR_RUSH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sugar Rush: Target creature gets +3/+0 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUGAR_RUSH, "Sugar Rush", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, 3, 0), Effect::draw(1)]),
    )
}
